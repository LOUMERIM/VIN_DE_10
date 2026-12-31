// Frame generation from the title's motion vectors and depth (crate::mvfg).
//
// Taken from LokesAMD (https://github.com/capivaracode-br/LokesAMD, crates/larp-gpu/src/mvfg.hlsl as of
// eb1438ef0, GPL-3.0-or-later, by its authors), which ported it from the PS5 frame generator of the same title
// (ps5-mvfg, native/m3b3/mvfg.comp); the rules and their numbers were tuned there against real frames. Left out
// here: its passes 7 to 9 (interface, anti-ghosting, shading rate). One source, compiled once per pass with PASS
// defined.
//
// Convention: motion vectors in render pixels after the title's scale, pointing from frame B (the newer, t = 1) to
// frame A (the older, t = 0): A(p + m(p)) = B(p). Depth is kept as rz, 1 at the near plane and 0 at the far one
// (the title's own depth where it is inverted, else 1 - depth), so "farther" is "smaller" in every comparison.
//
// HDR is defined beside PASS.
//
// passes: 1 prep (B's motion dilated by nearest depth), 0 clear (keys and level 0, before each generated frame),
// 2 scatter keys (B's texels to time t, 2x2 footprint, the nearest wins), 3 scatter motion (the winners),
// 7 close (after 3; ours: the cracks of a near thing that is larger at t than in B),
// 8 and 9 (after 7; ours): keys and motion of what the frame before shows and B does not, by the title's camera,
// 4 pyramid down (farthest valid child), 5 pyramid up (holes take the parent),
// 10 (ours) how far off is what one sees through a window, 6 resolve at the picture's size.

cbuffer Constants : register(b0)
{
    uint2 rsz;      // the size of B's motion and depth in use (render pixels)
    uint2 rszA;     // A's
    uint2 osz;      // the picture's size
    float2 vscale;  // B's motion vectors to render pixels
    float2 vscaleA; // A's
    float t;        // this generated frame's time, 0 (A) to 1 (B)
    uint level;     // passes 4 and 5: the finer level of the two
    uint flags;
    float nearp;    // the near and far plane distances
    float farp;
    uint pad0;
    // Where what stands still goes (ours; with F_CAMERA): float4(pixel, depth, 1) times this is its pixel and depth in
    // the frame before (pass 1: from B to A) or in this one (the other passes: from A to B), times the last part.
    row_major float4x4 cam;
};

// flags
#define F_DEPTH_INVERTED 1u
// (2 was the kind of picture, now HDR: 1 for a linear scRGB one (half float), 0 for a display-encoded one. Asked of
// each texel read, the card worked out both and threw one away, six powers a texel: 1.6 of the resolve's 3.1 ms.)
#define F_SHOW_B 4u    // no history (first frame, reset): the generated frame is B
#define F_NOGAP 8u
#define F_NOEDGE 16u
#define F_NOSHADE 32u
#define F_NOCORE 64u
#define F_NOBOTH 128u
#define F_MVFLIP 256u  // the title's vectors point the other way
#define F_NOCLOSE 512u
#define F_NOAROUND 1024u
#define F_CAMERA 2048u
#define F_APART 8192u // the interface and its texts are not in the picture
// The keys of what the frame before shows and B does not (passes 8 and 9)
#define KEY_A 0x80000000u
#define F_NOFRINGE 0x80000000u
#define F_NOGLASS 0x40000000u
#define F_NOWIDE 0x4000u
#define F_NOBARS 0x20000000u

Texture2D<float4> frameA : register(t0);
Texture2D<float4> frameB : register(t1);
Texture2D<float4> depthB : register(t2);
Texture2D<float4> mvB : register(t3);
Texture2D<float4> depthA : register(t4);
Texture2D<float4> mvA : register(t5);
RWTexture2D<float4> dil : register(u0);
RWBuffer<uint> keys : register(u1);
RWTexture2D<float4> lvl[7] : register(u2);
RWTexture2D<float4> outImg : register(u9);
RWTexture2D<float4> dilA : register(u10); // the frame before's dilated motion
SamplerState linearClamp : register(s0);

float rz_of(float d) { return (flags & F_DEPTH_INVERTED) != 0u ? d : 1.0 - d; }
float meters(float rz)
{
    const float n = min(nearp, farp), f = max(nearp, farp);
    const float far_inf = n / max(rz, 1e-9);
    const float finite = n * f / (n + max(rz, 0.0) * (f - n));
    return rz <= 0.0 ? 1e5 : ((f > 1e6 || f <= n) ? far_inf : finite);
}
float2 mv_of(Texture2D<float4> tex, int2 q, float2 s)
{
    const float2 m = tex.Load(int3(q, 0)).xy * s;
    return (flags & F_MVFLIP) != 0u ? -m : m;
}
float rzB(int2 q) { return rz_of(depthB.Load(int3(clamp(q, int2(0, 0), int2(rsz) - 1), 0)).x); }
float rzA(int2 q) { return rz_of(depthA.Load(int3(clamp(q, int2(0, 0), int2(rszA) - 1), 0)).x); }
float2 mB(int2 q) { return mv_of(mvB, clamp(q, int2(0, 0), int2(rsz) - 1), vscale); }
float2 mA(int2 q) { return mv_of(mvA, clamp(q, int2(0, 0), int2(rszA) - 1), vscaleA); }
uint2 blocks() { return (osz + 15u) / 16u; }
// The black bars above and below a cutscene (ours). The title marks what they cover, whole tiles of 8 x 8 render pixels:
// the greatest depth there is, a motion of -10000. The bars themselves are up to a tile wider and end in a soft edge, and
// the scene goes on under them in depth and motion. Taken for scene, their black came out of them as torn strips, under a
// sleeve at the lower edge. They are where the picture ends, as its sides are: for each frame its open rows.
bool barred(float rz) { return rz >= 1.0 && (flags & F_NOBARS) == 0u; }
// (Worked out once a picture, by pass 0, and kept behind the blocks: A's first open row and the one past its last, B's.)
uint rows_at() { return rsz.x * rsz.y + blocks().x * blocks().y; }
// (Behind them one a block again: what stays near it, by pass 11.)
uint stays_at(uint2 block) { return rows_at() + 4u + block.y * blocks().x + block.x; }

#if PASS == 1 // ---------------- prep: dilate B's motion by nearest depth ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    // Two rings of 8 around the texel, the depths read once (the outer ring's not in the sky), the motions only where they are asked for.
    const int2 DIRS[8] = { int2(1, 0), int2(1, 1), int2(0, 1), int2(-1, 1), int2(-1, 0), int2(-1, -1), int2(0, -1), int2(1, -1) };
    const int ROWS[9] = { 6, 7, 8, 5, 0, 1, 4, 3, 2 }; // the 3x3's texels row by row
    float ds[17];
    [unroll] for (int i = 0; i < 17; ++i)
    {
        ds[i] = i < 9 ? rzB(o + (i == 0 ? int2(0, 0) : DIRS[(i - 1) & 7])) : 0.0;
        if (barred(ds[i]))
            ds[i] = -1.0;
    }
    // A bar is no thing of the scene: it goes nowhere, and what is beside it does not go with it.
    [branch] if (ds[0] < 0.0)
    {
        dil[o] = float4(0.0, 0.0, 0.0, 0.0);
        return;
    }
    float bd = -1.0;
    int bi = 0;
    [unroll] for (int k = 0; k < 9; ++k)
        if (ds[ROWS[k]] > bd)
        {
            bd = ds[ROWS[k]];
            bi = ROWS[k];
        }
    float2 bm = mB(o + (bi == 0 ? int2(0, 0) : DIRS[(bi - 1) & 7]));
    // An object's edge texels carry a mix of its motion and the background's; they scattered half-way into the gap
    // beside it as a streak in the object's color. Where something clearly farther is within 2 texels, take, of the
    // texels about as near as the nearest, the one whose motion differs most from that farther thing's.
    [branch] if (bd > 0.0 && (flags & F_NOEDGE) == 0u)
    {
        [unroll] for (int g = 9; g < 17; ++g)
            ds[g] = rzB(o + DIRS[g - 9] * 2);
        float fd = 1e30;
        int fi = 1;
        [unroll] for (int f = 1; f < 17; ++f)
            if (!barred(ds[f]) && ds[f] >= 0.0 && ds[f] < fd)
            {
                fd = max(ds[f], 0.0);
                fi = f;
            }
        [branch] if (fd < 1e30 && meters(fd) > meters(bd) * 1.2 + 0.1)
        {
            const float2 fm = mB(o + DIRS[(fi - 1) & 7] * (1 + ((fi - 1) >> 3)));
            float best = -1.0;
            [unroll] for (int j = 0; j < 17; ++j)
                [branch] if (ds[j] > bd * 0.9 && !barred(ds[j]))
                {
                    const float2 mj = mB(o + (j == 0 ? int2(0, 0) : DIRS[(j - 1) & 7] * (1 + ((j - 1) >> 3))));
                    const float e = length(mj - fm);
                    if (e > best)
                    {
                        best = e;
                        bm = mj;
                    }
                }
        }
    }
    // z: the nearest depth of the 3x3, which the resolve asks for too (near_edge), of this frame and the one before.
    // w: 2 for what stands still, by the camera: its own motion is the camera's.
    float kind = 1.0;
    if ((flags & F_CAMERA) != 0u)
    {
        const float2 at = float2(o) + 0.5;
        const float4 h = mul(float4(at, max(ds[0], 0.0), 1.0), cam);
        const float2 m = h.xy / h.w - at;
        if (h.w > 0.0 && length(mB(o) - m) < 0.5 + 0.03 * length(m))
            kind = 2.0;
    }
    dil[o] = float4(bm, max(bd, 0.0), kind);
}
#elif PASS == 0 // ---------------- clear: keys and level 0; the open rows ----------------
// How many rows from the picture's edge on are not to be read, of a frame with `size` render pixels.
float closed(bool a, bool below, int2 size)
{
    int n = 0;
    [loop] for (; n < size.y / 4; ++n)
    {
        const int2 q = int2(size.x / 2, below ? size.y - 1 - n : n);
        if (!barred(a ? rzA(q) : rzB(q)))
            break;
    }
    // (To the end of the marks, a tile and the soft edge, 16 rows of 1080.)
    return n == 0 ? 0.0 : float(n + 8) * float(osz.y) / float(size.y) + float(osz.y) * (16.0 / 1080.0);
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    keys[uint(o.y) * rsz.x + uint(o.x)] = 0u;
    lvl[0][o] = float4(0.0, 0.0, 0.0, 0.0);
    [branch] if (all(o == int2(0, 0)))
    {
        const float high = float(osz.y);
        const float4 open = float4(closed(true, false, int2(rszA)), high - closed(true, true, int2(rszA)),
            closed(false, false, int2(rsz)), high - closed(false, true, int2(rsz)));
        [unroll] for (uint k = 0u; k < 4u; ++k)
            keys[rows_at() + k] = asuint(open[k]);
    }
}
#elif PASS == 2 || PASS == 3 // ---------------- scatter: B's texels to their place at time t ----------------
void splat(float2 pos, uint key, float4 v)
{
    const int2 f = int2(floor(pos));
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = f + int2(j & 1, j >> 1);
        if (q.x < 0 || q.y < 0 || q.x >= int(rsz.x) || q.y >= int(rsz.y))
            continue;
        const uint i = uint(q.y) * rsz.x + uint(q.x);
#if PASS == 2
        uint was;
        InterlockedMax(keys[i], key, was);
#else
        if (keys[i] == key)
            lvl[0][q] = v;
#endif
    }
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    const float4 v = dil[o];
    if (v.w < 0.5)
        return;
    // The nearest texel wins a place, but depth is B's, and the road just behind a car has come nearer since the time
    // being generated: depths within 20 % tie (log steps), and of those the slower texel wins - what stands still on
    // screen is what was in front.
    uint key = 1u; // the sky (depth 0) still counts
    if (v.z > 0.0)
    {
        const int q = max(int(floor((log2(v.z) + 40.0) * 3.8018)), 0); // 1 / log2(1.2)
        key = ((uint(q) << 8) | uint(255 - min(int(length(v.xy)), 255))) + 1u;
    }
    splat(float2(o) + (1.0 - t) * v.xy, key, float4(v.xy, v.z, 1.0));
}
#elif PASS == 7 // ---------------- close: a near thing's cracks ----------------
// What moves away from the camera (or turns) is smaller in B than at t: its texels, put 2 and more apart, leave rows
// of cracks, with nothing in them or with what lies behind it, and a face at 15 frames a second was shown with dots of
// the wall in it. A crack is a texel between two of one surface, by their depth, that were side by side in B and are
// not any more at t (one seen between two fingers was as wide in B); it takes what is between their motions.
#define REACH 4
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y) || (flags & F_NOCLOSE) != 0u)
        return;
    const float4 own = lvl[0][o];
    const float own_m = own.w > 0.5 ? meters(own.z) : 1e30;
    const int2 LINES[4] = { int2(1, 0), int2(0, 1), int2(1, 1), int2(1, -1) };
    float4 best = float4(0.0, 0.0, -1.0, 0.0);
    [loop] for (int l = 0; l < 4; ++l)
    {
        // The nearest thing to either side. (Not a crack closed already: it says nothing of where B's texels were.)
        float4 side[2] = { float4(0.0, 0.0, -1.0, 0.0), float4(0.0, 0.0, -1.0, 0.0) };
        [loop] for (int k = 0; k < 2 * REACH; ++k)
        {
            const int s = k & 1, d = (k >> 1) + 1;
            const int2 q = o + LINES[l] * (s == 0 ? -d : d);
            if (any(q < int2(0, 0)) || any(q >= int2(rsz)))
                continue;
            const float4 v = lvl[0][q];
            if (v.w > 0.5 && v.w < 1.5 && v.z > side[s].z * 1.05)
                side[s] = float4(v.xyz, float(d));
        }
        if (min(side[0].z, side[1].z) <= 0.0)
            continue;
        const float za = meters(side[0].z), zb = meters(side[1].z);
        if (max(za, zb) > min(za, zb) * 1.2 + 0.1 || own_m < max(za, zb) * 1.2 + 0.1)
            continue;
        const float2 apart = float2(LINES[l]) * (side[0].w + side[1].w);
        const float2 in_b = apart - (1.0 - t) * (side[1].xy - side[0].xy);
        if (length(in_b) > 2.6 || length(apart) - length(in_b) < 0.7)
            continue;
        const float k_ = side[0].w / (side[0].w + side[1].w);
        const float3 v = lerp(side[0].xyz, side[1].xyz, k_);
        if (v.z > best.z)
            best = float4(v, 2.0);
    }
    if (best.w > 0.5)
    {
        lvl[0][o] = best;
        keys[uint(o.y) * rsz.x + uint(o.x)] = 1u;
    }
}
#elif PASS == 12 || PASS == 13 // ---------------- wide cracks: what a thing hides of itself in B ----------------
// As a head turns, a cheek goes 20 pixels and the nose or the hair beside it 3: what the one hides of the other in B lies
// open at t, with the wall in it. Two texels of one thing, side by side in B, that are further apart at t have between them
// what A shows there; it goes as what is between their motions, and is taken from A alone (w 2.25). Only where nothing of
// B lands, or something clearly farther, and A has something as near there. (Not what stands still: the camera says all of
// it, passes 8 and 9.)
void link(float4 v0, float4 v1, float2 from, float2 to)
{
    if (v1.w < 0.5 || v1.w > 1.5 || v1.z <= 0.0 || max(v0.z, v1.z) > min(v0.z, v1.z) * 1.08)
        return;
    const float2 way_ = to - from;
    const float n = max(abs(way_.x), abs(way_.y));
    if (n < 2.0 || n > 48.0)
        return;
    const int steps = int(n + 0.5);
    const float2 toA = float2(rszA) / float2(rsz);
    [loop] for (int s = 1; s < steps; ++s)
    {
        const float k = float(s) / float(steps);
        const float4 v = lerp(v0, v1, k);
        const float2 at = from + way_ * k;
        const float2 a = (at + 0.5 + t * v.xy) * toA;
        if (any(a < float2(0.0, 0.0)) || any(a >= float2(rszA)))
            continue;
        const float zA = rzA(int2(a));
        if (zA > v.z * 1.12 || zA < v.z * 0.88)
            continue;
        const uint key = ((uint(max(int(floor((log2(v.z) + 40.0) * 3.8018)), 0)) << 8) | uint(255 - min(int(n), 255))) + 1u;
        const int2 f = int2(floor(at));
        for (int j = 0; j < 4; ++j)
        {
            const int2 q = f + int2(j & 1, j >> 1);
            if (any(q < int2(0, 0)) || any(q >= int2(rsz)))
                continue;
            const uint i = uint(q.y) * rsz.x + uint(q.x);
#if PASS == 12
            const float4 own = lvl[0][q];
            if (own.w > 0.5 && own.z > v.z * 0.8)
                continue;
            uint was;
            InterlockedMax(keys[i], key, was);
#else
            if (keys[i] == key && lvl[0][q].w != 1.0)
                lvl[0][q] = float4(v.xyz, 2.25);
            else if (keys[i] == key && lvl[0][q].z <= v.z * 0.8)
                lvl[0][q] = float4(v.xyz, 2.25);
#endif
        }
    }
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x + 1 >= int(rsz.x) || o.y + 1 >= int(rsz.y))
        return;
    const float4 v = dil[o];
    if (v.w < 0.5 || v.w > 1.5 || v.z <= 0.0)
        return;
    const float2 at = float2(o) + (1.0 - t) * v.xy;
    const float4 x = dil[o + int2(1, 0)], y = dil[o + int2(0, 1)];
    link(v, x, at, float2(o) + float2(1.0, 0.0) + (1.0 - t) * x.xy);
    link(v, y, at, float2(o) + float2(0.0, 1.0) + (1.0 - t) * y.xy);
}
#elif PASS == 8 || PASS == 9 // ---------------- what the frame before shows and B does not ----------------
// A's texels of what stands still, taken to time t by the camera: what a face covers in B, or has left the frame. A's
// vectors say how far it went before A, not after; its neighbors in B are other things, near and far, that go other
// ways as the camera goes round someone, and a guess from them left torn bits of bars and walls beside heads.
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rszA.x) || o.y >= int(rszA.y) || dilA[o].w < 1.5)
        return;
    const float rz = max(rzA(o), 0.0);
    const float2 at = float2(o) + 0.5;
    const float4 h = mul(float4(at, rz, 1.0), cam);
    if (h.w <= 0.0)
        return;
    const float3 b = h.xyz / h.w; // its place and depth in B
    const float2 m = at - b.xy;
    const float zb = meters(b.z);
    // Is it hidden in B, by something nearer there? (Something farther there: it went, and does not stand still.)
    const bool in_ = all(b.xy >= float2(0.0, 0.0)) && all(b.xy < float2(rsz));
    bool hidden = false;
    if (in_)
    {
        const float there = meters(rzB(int2(b.xy)));
        if (there > zb * 1.25 + 0.5)
            return;
        hidden = there < zb * 0.8 - 0.1;
    }
    uint key = 1u;
    if (b.z > 0.0)
        key = ((uint(max(int(floor((log2(b.z) + 40.0) * 3.8018)), 0)) << 8) | uint(255 - min(int(length(m)), 255))) + 1u;
    key |= KEY_A;
    const int2 f = int2(floor(at - t * m - 0.5));
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = f + int2(j & 1, j >> 1);
        if (any(q < int2(0, 0)) || any(q >= int2(rsz)))
            continue;
        const uint i = uint(q.y) * rsz.x + uint(q.x);
#if PASS == 8
        // Where B has something at that time, only what is hidden in B and clearly nearer.
        const float4 own = lvl[0][q];
        if (own.w > 0.5 && !(hidden && zb < meters(own.z) * 0.8 - 0.1))
            continue;
        uint was;
        InterlockedMax(keys[i], key, was);
#else
        if (keys[i] == key)
            lvl[0][q] = float4(m, rz, 3.0);
#endif
    }
}
#elif PASS == 11 // ---------------- what stays in place on screen near a block of 16 x 16 pixels ----------------
// The nearest thing within 130 pixels that moves less than 8 from A to B, and how much it does. (A pass of its own, once
// a frame of the title: looked for by each texel of the resolve that asks, it took 0.7 ms.)
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    if (any(id.xy >= blocks()))
        return;
    const float2 sc = float2(osz) / float2(rsz), c = float2(id.xy) * 16.0 + 8.0;
    float nearest = 0.0, moves = 0.0;
    [loop] for (int k = 0; k < 33; ++k)
    {
        const int d = k & 7;
        const float off = k == 32 ? 0.0 : k < 8 ? 20.0 : k < 16 ? 50.0 : k < 24 ? 90.0 : 130.0;
        const float2 to = float2(d == 0 || d == 1 || d == 7 ? off : d > 2 && d < 6 ? -off : 0.0, d > 0 && d < 4 ? off : d > 4 ? -off : 0.0);
        const float2 q = (c + to) / sc;
        if (any(q < float2(0.0, 0.0)) || any(q >= float2(rsz)))
            continue;
        const float rz = rzB(int2(q)), m = length(mB(int2(q)) * sc);
        if (rz > nearest && m < 8.0 && !barred(rz))
        {
            nearest = rz;
            moves = m;
        }
    }
    keys[stays_at(id.xy)] = f32tof16(nearest) << 16 | f32tof16(moves);
}
#elif PASS == 4 // ---------------- pyramid down: each cell = its farthest valid child ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    uint sw, sh, dw, dh;
    lvl[level].GetDimensions(sw, sh);
    lvl[level + 1].GetDimensions(dw, dh);
    const int2 o = int2(id.xy);
    if (o.x >= int(dw) || o.y >= int(dh))
        return;
    float4 best = float4(0.0, 0.0, 0.0, 0.0);
    float bd = 1e30;
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = o * 2 + int2(j & 1, j >> 1);
        if (q.x >= int(sw) || q.y >= int(sh))
            continue;
        const float4 v = lvl[level][q];
        if (v.w > 0.5 && v.z < bd)
        {
            bd = v.z;
            best = v;
        }
    }
    lvl[level + 1][o] = best;
}
#elif PASS == 5 // ---------------- pyramid up: a hole takes its parent ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    uint fw, fh, pw, ph;
    lvl[level].GetDimensions(fw, fh);
    lvl[level + 1].GetDimensions(pw, ph);
    const int2 o = int2(id.xy);
    if (o.x >= int(fw) || o.y >= int(fh))
        return;
    if (lvl[level][o].w > 0.5)
        return;
    const float4 p = lvl[level + 1][min(o / 2, int2(pw, ph) - 1)];
    if (p.w > 0.5)
        lvl[level][o] = float4(p.xyz, 1.0);
}
#elif PASS == 6 || PASS == 10 // ---------------- resolve: the generated frame at time t ----------------
static float4 rows; // the open rows (A's first and the one past its last, B's), read first of all
void read_rows()
{
    [unroll] for (uint k = 0u; k < 4u; ++k)
        rows[k] = asfloat(keys[rows_at() + k]);
}
// Is a place of the picture within a frame, and that frame's picture?
bool within(bool a, float2 q)
{
    const float2 y = a ? rows.xy : rows.zw;
    return q.x >= 0.0 && q.x < float(osz.x) && q.y >= y.x && q.y < y.y;
}
// Colors are worked on in "8-bit units", 0..255 of a display encoding (as stored for the title's 8-bit pictures, PQ
// for a linear HDR one), so every threshold means what it meant on the PS5.
float3 pq_encode(float3 lin)
{
    const float3 y = pow(max(lin * (80.0 / 10000.0), 0.0), 0.1593017578);
    return pow((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y), 78.84375);
}
float3 pq_decode(float3 e)
{
    const float3 p = pow(max(e, 0.0), 1.0 / 78.84375);
    return pow(max(p - 0.8359375, 0.0) / (18.8515625 - 18.6875 * p), 1.0 / 0.1593017578) * (10000.0 / 80.0);
}
#if HDR
float4 enc(float4 c) { return float4(pq_encode(c.rgb) * 255.0, c.a); }
#else
// (The 255 with a constant added that is always 0: with this one and out_of's both plain to see, what the compiler makes
// of the two is not what is written; the shading rule below came out otherwise, 5 % of the texels of a frame.)
float4 enc(float4 c) { return c * (255.0 + float(pad0)); }
#endif
float4 fetch(Texture2D<float4> s, int2 q) { return enc(s.Load(int3(clamp(q, int2(0, 0), int2(osz) - 1), 0))); }
float4 bilinear(Texture2D<float4> s, float2 q) { return enc(s.SampleLevel(linearClamp, q / float2(osz), 0.0)); }
float3 lp5(Texture2D<float4> s, float2 q)
{
    const int2 c = int2(q);
    float3 a = float3(0.0, 0.0, 0.0);
    for (int k = 0; k < 5; ++k)
    {
        const int2 off = k == 0 ? int2(0, 0) : int2((k & 1) != 0 ? 8 : -8, k > 2 ? 8 : -8);
        a += fetch(s, c + off).rgb;
    }
    return a / 5.0;
}
float4 out_of(float3 c, float a)
{
#if HDR
    return float4(pq_decode(c / 255.0), a);
#else
    return float4(saturate(c / 255.0), a / 255.0);
#endif
}
// is a texel next to this one, its corners included, clearly nearer than zP? (a background sample taken right beside
// something nearer carries its color: soft edges) The nearest of the 3x3 is what the prep pass kept, for both frames.
bool near_edge(bool inA_, int2 q, float zP)
{
    const float rz = inA_ ? dilA[clamp(q, int2(0, 0), int2(rszA) - 1)].z : dil[clamp(q, int2(0, 0), int2(rsz) - 1)].z;
    return meters(rz) < zP * 0.8 - 0.1;
}
// A background sample beside something nearer, taken again two or three texels off, at the first place clear of it
// (Lokes 1.1): the depth is coarser than the picture, so on that thing's outline it says background where the picture
// already has its color, and a tree's outline in A or B was drawn as dotted lines in the sky beside it. Between leaves,
// where no place is clear, the sample stays.
float4 beside(bool inA_, Texture2D<float4> s, float2 q, float2 k, float zP, float4 was)
{
    [loop] for (int i = 0; i < 16; ++i)
    {
        const int d = i & 7;
        const float2 way = float2(d == 0 || d > 5 ? 1.0 : (d == 2 || d == 3 || d == 4) ? -1.0 : 0.0, d == 1 || d == 2 || d == 6 ? 1.0 : (d == 4 || d == 5 || d == 7) ? -1.0 : 0.0);
        const float2 at = q + way * (i < 8 ? 2.0 : 3.0) * k;
        const int2 n = int2(at / k);
        if (within(inA_, at) && !near_edge(inA_, n, zP))
            return bilinear(s, at);
    }
    return was;
}
// A gap's motion from what B has around it (ours). What is seen in a gap was hidden in B by something nearer, and goes
// as the background beside it does. A's own motion, which the rules below ask, says how far things went before A, not
// after: with the camera turning faster or slower from one frame to the next, or frames of 50 and 70 ms, it refused
// the right motion, and what was left was torn bits of the scene beside a face or a bar. Here the depth says it: where
// a motion leads, A has something as far away as the thing it is taken from. The nearest such place in each of eight
// directions, of those the farthest things, their motions weighed by how near they are. (w 0: none.)
bool free_in_a(int2 q, float2 m)
{
    // By the camera all that stands still in A is at its place already (passes 8 and 9): what leads to such a thing is
    // wrong, but for the cracks between its texels, which go as it does.
    if ((flags & F_CAMERA) == 0u || dilA[q].w < 1.5)
        return true;
    const float2 at = float2(q) + 0.5;
    const float4 h = mul(float4(at, max(rzA(q), 0.0), 1.0), cam);
    return h.w > 0.0 && length(at - h.xy / h.w - m) < 1.5;
}
// And B would show it if nothing nearer were before it there (the thing that leaves a gap beside itself is not in it).
bool covered_in_b(float2 pr, float3 c)
{
    if ((flags & F_CAMERA) == 0u)
        return true;
    const float2 at = pr - (1.0 - t) * c.xy;
    if (any(at < float2(0.0, 0.0)) || any(at >= float2(rsz)))
        return true;
    const float z = meters(c.z), there = meters(rzB(int2(at)));
    return there < z * 0.8 - 0.1 || (there < z * 1.25 + 0.5 && length(mB(int2(at)) - c.xy) < 1.5);
}
float4 around(int2 r, float2 pr, float2 toA)
{
    const int2 DIRS[8] = { int2(1, 0), int2(1, 1), int2(0, 1), int2(-1, 1), int2(-1, 0), int2(-1, -1), int2(0, -1), int2(1, -1) };
    const int STEPS[11] = { 1, 2, 3, 5, 8, 12, 18, 26, 38, 54, 76 };
    float far_z = 0.0, near_w = 0.0;
    float4 sum = float4(0.0, 0.0, 0.0, 0.0), one = sum;
    [loop] for (int d = 0; d < 8; ++d)
        [loop] for (int s = 0; s < 11; ++s)
        {
            const int2 q = r + DIRS[d] * STEPS[s];
            if (any(q < int2(0, 0)) || any(q >= int2(rsz)))
                break;
            if (keys[uint(q.y) * rsz.x + uint(q.x)] == 0u)
                continue;
            const float4 c = lvl[0][q];
            const float z = meters(c.z);
            if (z * 1.2 + 0.1 < far_z)
                continue;
            const float2 at = (pr + t * c.xy) * toA;
            if (any(at < float2(0.0, 0.0)) || any(at >= float2(rszA)))
                continue;
            const float zA = meters(rzA(int2(at)));
            if (zA < z * 0.8 - 0.1 || zA > z * 1.25 + 0.5 || !free_in_a(int2(at), c.xy) || !covered_in_b(pr, c.xyz))
                continue;
            if (z > far_z * 1.2 + 0.1)
            {
                far_z = z;
                near_w = 0.0;
                sum = float4(0.0, 0.0, 0.0, 0.0);
            }
            const float w = 1.0 / float(STEPS[s] * STEPS[s]);
            sum += float4(c.xyz, 1.0) * w;
            if (w > near_w)
            {
                near_w = w;
                one = float4(c.xyz, 1.0);
            }
            break;
        }
    if (sum.w <= 0.0)
        return float4(0.0, 0.0, 0.0, 0.0);
    // (Two things as far away that go different ways: what is between them leads nowhere.)
    const float4 mean = float4(sum.xyz / sum.w, 1.0);
    const float2 at = (pr + t * mean.xy) * toA;
    const float zm = meters(mean.z), zA = meters(rzA(int2(at)));
    return length(mean.xy - one.xy) < 0.25 * length(one.xy) + 2.0 && zA > zm * 0.8 - 0.1 && zA < zm * 1.25 + 0.5 ? mean : one;
}
// A place that neither frame shows (a wall behind a door's frame in the one and behind a head in the other): the color
// of the farthest things around it, each from the frame that shows it, weighed by how near they are (w 0: none). Any
// motion would lead to bits of something else.
float4 between(float2 pr, float2 sc)
{
    const int2 DIRS[8] = { int2(1, 0), int2(1, 1), int2(0, 1), int2(-1, 1), int2(-1, 0), int2(-1, -1), int2(0, -1), int2(1, -1) };
    const int STEPS[12] = { 0, 1, 2, 3, 5, 8, 12, 18, 26, 38, 54, 76 };
    const int2 r = int2(pr);
    float far_z = 0.0;
    float4 sum = float4(0.0, 0.0, 0.0, 0.0);
    [loop] for (int d = 0; d < 8; ++d)
    {
        // How far to the first thing there: in strides, then one by one within the last of them.
        int from = 0, to = 0;
        [loop] for (int s = 1; s < 12 && to == 0; ++s)
        {
            const int2 q = r + DIRS[d] * STEPS[s];
            if (any(q < int2(0, 0)) || any(q >= int2(rsz)))
                break;
            if (keys[uint(q.y) * rsz.x + uint(q.x)] != 0u)
            {
                from = STEPS[s - 1] + 1;
                to = STEPS[s];
            }
        }
        if (to == 0)
            continue;
        [loop] for (; from < to; ++from)
        {
            const int2 q = r + DIRS[d] * from;
            if (keys[uint(q.y) * rsz.x + uint(q.x)] != 0u)
                break;
        }
        // (One more than the first there: at its edge it may carry the color of what is before it.)
        int2 q = r + DIRS[d] * from;
        const int2 on = q + DIRS[d];
        if (all(on >= int2(0, 0)) && all(on < int2(rsz)) && keys[uint(on.y) * rsz.x + uint(on.x)] != 0u && lvl[0][on].z <= lvl[0][q].z * 1.05)
            q = on;
        const float4 c = lvl[0][q];
        const float z = min(meters(c.z), 1e4);
        if (z * 1.2 + 0.1 < far_z)
            continue;
        const bool a = keys[uint(q.y) * rsz.x + uint(q.x)] >= KEY_A;
        const float2 at = float2(q) + 0.5 + (a ? t : t - 1.0) * c.xy;
        if (!within(a, at * sc))
            continue;
        if (z > far_z * 1.2 + 0.1)
        {
            far_z = z;
            sum = float4(0.0, 0.0, 0.0, 0.0);
        }
        const float w = 1.0 / (float(from) * float(from) * float(dot(DIRS[d], DIRS[d])));
        float3 color = float3(0.0, 0.0, 0.0);
        [unroll] for (int k = 0; k < 4; ++k)
        {
            const float2 p4 = at * sc + float2((k & 1) != 0 ? 2.0 : -2.0, (k & 2) != 0 ? 2.0 : -2.0);
            color += 0.25 * (a ? bilinear(frameA, p4).rgb : bilinear(frameB, p4).rgb);
        }
        sum += float4(color, 1.0) * w;
    }
    return sum.w > 0.0 ? float4(sum.rgb / sum.w, 1.0) : float4(0.0, 0.0, 0.0, 0.0);
}
// Where what stands still is seen along a line of sight at the depth `rz`: its motion from A to B, in render pixels.
float2 way(float2 pr, float2 w, float rz)
{
    [unroll] for (int it = 0; it < 2; ++it)
    {
        const float2 a = pr + t * w;
        const float4 h = mul(float4(a, rz, 1.0), cam);
        w = a - h.xy / max(h.w, 1e-9);
    }
    return w;
}
bool inside(float2 q) { return within(true, q) && within(false, q); }
// Is the thing seen at `r` smaller in B than at t, as the side of a head that turns away? From its texels two to either
// side: 0 at 0.7 of its size there, 1 at 0.4.
float squeezed(int2 r, float4 v)
{
    float least = 1.0;
    [unroll] for (int k = 0; k < 2; ++k)
    {
        const int2 e = k == 0 ? int2(2, 0) : int2(0, 2);
        const float4 a = lvl[0][max(r - e, int2(0, 0))], b = lvl[0][min(r + e, int2(rsz) - 1)];
        const bool a_ = a.w > 0.5 && abs(a.z - v.z) < 0.08 * v.z, b_ = b.w > 0.5 && abs(b.z - v.z) < 0.08 * v.z;
        if (!a_ && !b_)
            continue;
        const float2 d = (b_ ? b.xy : v.xy) - (a_ ? a.xy : v.xy);
        const float2 apart_ = float2(e) * (a_ && b_ ? 2.0 : 1.0);
        least = min(least, length(apart_ - (1.0 - t) * d) / length(apart_));
    }
    return saturate((0.7 - least) / 0.3);
}
#if PASS == 10 // ---------------- what is seen through a window: how far off it is, a block of 16 x 16 pixels ----------------
// The depth and the motion there are the glass's, and with the camera going sideways what lies behind it goes less, so the
// two frames put it in two places (ours, S57). Where they disagree on a block that stands still, the camera's way for things
// farther along the same line of sight is tried, and the depth kept at which the two agree clearly better. After LumeGX's
// for the dirt on a pane (e03fdb6bd, GPL-3.0-or-later), which looks nearer in place of farther.
// How badly A and B agree around a place that goes by `m`: 24 x 24 pixels. (LumeGX's leaves out how much brighter one is on
// the whole; behind a window that hides the fault where the view changes slowly: 39 % of a made-up one wrong, not 17.)
float apart(float2 c, float2 m)
{
    const float2 a = c + t * m, b = c - (1.0 - t) * m;
    if (!inside(a - 12.0) || !inside(a + 12.0) || !inside(b - 12.0) || !inside(b + 12.0))
        return 1e3;
    float off = 0.0;
    [unroll] for (int k = 0; k < 16; ++k)
    {
        const float2 by = float2(k % 4, k / 4) * 6.0 - 9.0;
        off += abs(dot(bilinear(frameA, a + by).rgb - bilinear(frameB, b + by).rgb, float3(0.3, 0.59, 0.11))) / 16.0;
    }
    return off;
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const uint2 n = blocks();
    if (any(id.xy >= n))
        return;
    const uint at = rsz.x * rsz.y + id.y * n.x + id.x;
    keys[at] = 0u;
    read_rows();
    const float2 sc = float2(osz) / float2(rsz);
    const float2 c = float2(id.xy) * 16.0 + 8.0, pr = c / sc;
    const float4 v = lvl[0][clamp(int2(pr), int2(0, 0), int2(rsz) - 1)];
    // (Nearer than 60 m, and going as the camera says.)
    if (v.w < 0.5 || v.z <= 0.0 || meters(v.z) > 60.0 || length(way(pr, v.xy, v.z) - v.xy) > 1.0)
        return;
    // (A pane is flat: what stands before something else, bars and people's outlines, disagrees for its own reasons.)
    [unroll] for (int e = 0; e < 4; ++e)
    {
        const float4 to = lvl[0][clamp(int2(pr + (float2(e & 1, e >> 1) * 28.0 - 14.0) / sc), int2(0, 0), int2(rsz) - 1)];
        if (to.w < 0.5 || abs(to.z - v.z) > 0.1 * v.z)
            return;
    }
    const float first = apart(c, v.xy * sc);
    if (first < 3.0 || first >= 1e3)
        return;
    const float FAR[6] = { 0.6, 0.35, 0.18, 0.08, 0.03, 0.0 };
    float least = min(first * 0.45, first - 1.5), found = -1.0;
    [loop] for (int k = 0; k < 6; ++k)
    {
        const float2 w = way(pr, v.xy, v.z * FAR[k]);
        if (length((w - v.xy) * sc) < 1.0) // (no farther off than that it does not show)
            continue;
        const float off = apart(c, w * sc);
        if (off < least)
        {
            least = off;
            found = v.z * FAR[k];
        }
    }
    if (found >= 0.0)
        keys[at] = asuint(found) | 0x80000000u;
}
#else
// How deep what is seen through a window is around a place, by pass 10, and how sure that is (0 where there is none).
float2 behind(float2 c)
{
    const float2 g = c / 16.0, f = frac(g) - 0.5;
    const uint2 n = blocks();
    // (A window is wide; a lone block or two is scenery that agreed by chance.)
    const float2 ws[3] = { 0.5 * (0.5 - f) * (0.5 - f), 0.75 - f * f, 0.5 * (0.5 + f) * (0.5 + f) };
    float2 a = float2(0.0, 0.0);
    [unroll] for (int k = 0; k < 9; ++k)
    {
        const uint2 b = uint2(clamp(int2(g) + int2(k % 3, k / 3) - 1, int2(0, 0), int2(n) - 1));
        const uint z = keys[rsz.x * rsz.y + b.y * n.x + b.x];
        a += float2(asfloat(z & 0x7FFFFFFFu), 1.0) * (ws[k % 3].x * ws[k / 3].y * float(z >> 31));
    }
    return float2(a.x / max(a.y, 1e-6), saturate(a.y * 2.5 - 1.0));
}
// How unlike the two frames are around two places: nine texels, the greatest channel of each.
float unlike(float2 qa, float2 qb)
{
    float all_ = 0.0;
    [unroll] for (int k = 0; k < 9; ++k)
    {
        const float2 o = float2(k % 3 - 1, k / 3 - 1) * 6.0;
        const float3 d = abs(bilinear(frameA, qa + o).rgb - bilinear(frameB, qb + o).rgb);
        all_ += max(d.r, max(d.g, d.b));
    }
    return all_;
}
// Is there something nearby that stays in place on screen while what is seen at `c` moves by `m`, and is not farther off?
// A shadow that stays is cast by such a thing: the car, on the road that rushes by under it. (Marks on a wall or a face,
// and bars, are as bright in the same place of two frames by chance, and were left where they were.)
bool beside_still(float2 c, float2 m, float rz)
{
    const uint s = keys[stays_at(min(uint2(c) / 16u, blocks() - 1u))];
    return s >> 16 != 0u && f16tof32(s & 0xFFFFu) < 0.2 * length(m) && meters(f16tof32(s >> 16)) < meters(rz) * 1.1 + 0.1;
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 p = int2(id.xy);
    if (p.x >= int(osz.x) || p.y >= int(osz.y))
        return;
    if ((flags & F_SHOW_B) != 0u)
    {
        outImg[p] = frameB.Load(int3(p, 0));
        return;
    }
    read_rows();
    // The bars and their soft edges stay where they are.
    [branch] if (float(p.y) < max(rows.x, rows.z) || float(p.y) >= min(rows.y, rows.w))
    {
        const float4 a1 = fetch(frameA, p), b1 = fetch(frameB, p);
        outImg[p] = out_of(lerp(a1.rgb, b1.rgb, t), b1.a);
        return;
    }
    const float2 sc = float2(osz) / float2(rsz);
    const float2 scA = float2(osz) / float2(rszA);
    const int2 r = clamp(int2(float2(p) / sc), int2(0, 0), int2(rsz) - 1);
    float4 v = lvl[0][r];
    // no motion found at any pyramid level (a band wider than the coarsest cell where the scene enters the frame while
    // turning): B's own motion here
    if (v.w < 0.5)
        v = float4(mB(r), rzB(r), 1.0);
    const uint of = keys[uint(r.y) * rsz.x + uint(r.x)];
    const bool hole = of == 0u || of >= KEY_A;
    // Taken there from A by the camera: nothing to guess.
    const bool known = v.w > 2.5;
    // A gap because B's part has left the frame, not because something covers it (at speed: a line and a box along the
    // bottom and right): B's own motion continued past the frame edge, followed back to the last place inside the frame.
    bool offB = false;
    [branch] if (hole && !known && (flags & F_NOCORE) == 0u)
    {
        float2 M = v.xy;
        const float2 pr = (float2(p) + 0.5) / sc, rlow = float2(0.0, rows.z / sc.y), rlim = float2(float(rsz.x), rows.w / sc.y);
        for (int it = 0; it < 4 && !offB; ++it)
        {
            const float2 d = (1.0 - t) * M;
            float2 q = pr - d;
            const bool out_ = !(all(q >= rlow) && all(q < rlim));
            if (out_)
            {
                float s = 1.0;
                if (q.x < 0.5)
                    s = min(s, (pr.x - 0.5) / max(d.x, 1e-3));
                if (q.x > rlim.x - 0.5)
                    s = min(s, (pr.x - (rlim.x - 0.5)) / min(d.x, -1e-3));
                if (q.y < rlow.y + 0.5)
                    s = min(s, (pr.y - (rlow.y + 0.5)) / max(d.y, 1e-3));
                if (q.y > rlim.y - 0.5)
                    s = min(s, (pr.y - (rlim.y - 0.5)) / min(d.y, -1e-3));
                q = pr - max(s, 0.0) * d;
            }
            const int2 iq = clamp(int2(q), int2(0, 0), int2(rsz) - 1);
            const float2 n = mB(iq);
            if (out_ && length(n - M) < 0.25 * length(M) + 2.0)
            {
                offB = true;
                v.xyz = float3(n, rzB(iq));
            }
            M = n;
        }
    }
    // A gap (nothing of B lands here: it was hidden in B, so it is background). The pyramid's fill often hands it the
    // motion of the object that left, a block-shaped ghost beside the character on camera turns. Candidates: that fill,
    // then A's own motion followed to this place; a candidate is valid when A, where it lands, moves the way it
    // assumes; of the valid ones the farthest wins.
    float4 beside_it = float4(0.0, 0.0, 0.0, 0.0);
    [branch] if (hole && !known && !offB && (flags & F_NOAROUND) == 0u)
        beside_it = around(r, (float2(p) + 0.5) / sc, sc / scA);
    [branch] if (hole && !known && !offB && beside_it.w <= 0.5 && (flags & F_CAMERA) != 0u && (flags & F_NOAROUND) == 0u)
    {
        const float4 color = between((float2(p) + 0.5) / sc, sc);
        if (color.w > 0.5)
        {
            outImg[p] = out_of(color.rgb, fetch(frameB, p).a);
            return;
        }
    }
    if (beside_it.w > 0.5)
        v.xyz = beside_it.xyz;
    else [branch] if (hole && !known && !offB && (flags & F_NOGAP) == 0u)
    {
        float2 cm = v.xy;
        float3 best = v.xyz, near_ = v.xyz;
        float best_z = -1.0, near_r = 1e30;
        for (int it = 0; it < 5; ++it)
        {
            const float2 q = ((float2(p) + 0.5) / sc + t * cm) * (sc / scA);
            const bool in_ = all(q >= float2(0.0, 0.0)) && all(q < float2(rszA));
            const int2 iq = clamp(int2(q), int2(0, 0), int2(rszA) - 1);
            const float2 am = mA(iq);
            const float ad = rzA(iq);
            const float rr = length(am - cm);
            if (in_ && rr < near_r)
            {
                near_r = rr;
                near_ = float3(cm, ad);
            }
            if (in_ && rr < max(2.0, 0.25 * length(cm)) && meters(ad) > best_z)
            {
                best_z = meters(ad);
                best = float3(cm, ad);
            }
            cm = am;
        }
        v.xyz = best_z >= 0.0 ? best : near_;
    }
    const float2 m = v.xy * sc;
    const float2 c = float2(p) + 0.5;
    float2 qA = c + t * m;
    float2 qB = c - (1.0 - t) * m;
    const float2 lim = float2(osz);
    const bool inA = within(true, qA), inB = within(false, qB);
    // (What a bar covers has the color of the nearest open row, as past the sides of the picture.)
    if (rows.x > 0.0)
        qA.y = clamp(qA.y, rows.x + 0.5, rows.y - 0.5);
    if (rows.z > 0.0)
        qB.y = clamp(qB.y, rows.z + 0.5, rows.w - 0.5);
    float4 cA = bilinear(frameA, qA);
    float4 cB = bilinear(frameB, qB);
    bool visA = inA;
    float squeeze = 0.0; // how much smaller in B than at t what is seen here is: A shows more of it
    float softA = 1.0; // A's share, lowered step by step as A's own motion disagrees (a hard switch showed as outlines)
    float2 mA_land = float2(1e4, 1e4); // A's own motion where the A sample lands (unknown: huge)
    bool behindA = false; // something clearly nearer is before the place in A (ours)
    const bool visB0 = !hole && inB;
    if (visA)
    {
        // is the point hidden in A by something nearer, or did A show something much farther there?
        int2 ra = clamp(int2(qA / scA), int2(0, 0), int2(rszA) - 1);
        const float zP = meters(v.z);
        float zA = meters(rzA(ra));
        behindA = zA < zP * 0.8 - 0.1;
        // the far limit grows with the motion: a road rushing at the camera is 2-3 m farther in A than in B
        const float far_k = (flags & F_NOCORE) == 0u ? length(m) / 150.0 : 0.0;
        visA = zA > zP * 0.97 - 0.05 && zA < zP * (1.3 + far_k) + 1.0;
        // (Or is it in one of the texels next to it? On a ceiling seen at a flat angle each row is 3 % and more nearer
        // than the next, and in hair every other texel is of what is behind it: rows and dots were A's, B's, A's, B's.)
        [branch] if (!visA)
        {
            float2 dim;
            depthA.GetDimensions(dim.x, dim.y);
            const float2 f = floor(qA / scA - 0.5);
            [loop] for (int k = 0; k < 4 && !visA; ++k)
            {
                // Two by two of the four by four around the place.
                const float2 n = f + float2((k & 1) != 0 ? 2.0 : 0.0, (k & 2) != 0 ? 2.0 : 0.0);
                const float4 d = depthA.GatherRed(linearClamp, n / dim);
                const int2 at[4] = { int2(-1, 0), int2(0, 0), int2(0, -1), int2(-1, -1) };
                [unroll] for (int l = 0; l < 4; ++l)
                {
                    const int2 q = int2(n) + at[l];
                    const float z = meters(rz_of(d[l]));
                    if (!visA && z > zP * 0.97 - 0.05 && z < zP * (1.3 + far_k) + 1.0 && all(q >= int2(0, 0)) && all(q < int2(rszA)))
                    {
                        visA = true;
                        ra = q;
                    }
                }
            }
            behindA = behindA && !visA;
        }
        mA_land = mA(ra);
        // a car's bumper and the road under it are almost equally far: compare A's own motion there too
        if (visA && visB0)
        {
            const float lim_m = max(4.0, 0.6 * length(v.xy));
            softA = 1.0 - saturate((length(mA_land - v.xy) - lim_m) / (0.5 * lim_m));
            [branch] if (softA < 1.0 && (flags & F_NOWIDE) == 0u)
            {
                squeeze = squeezed(r, v);
                softA = lerp(softA, 1.0, squeeze);
            }
        }
    }
    const float dA0 = rzA(int2(float2(p) / scA));
    bool visB = visB0;
    // the character's outline as a hairline in the sky on both sides on camera turns: one sample lands right beside
    // the character in its frame and carries the soft edge; the other frame has a clean sample: use that one alone
    if ((visA || visB) && (flags & F_NOFRINGE) == 0u)
    {
        const float zE = meters(v.z);
        const bool eA = visA && near_edge(true, int2(qA / scA), zE);
        const bool eB = visB && near_edge(false, int2(qB / sc), zE);
        if (visB && eA && !eB)
            visA = false;
        else if (visA && eB && !eA)
            visB = false;
        else
        {
            [branch] if (eA)
                cA = beside(true, frameA, qA, scA, zE, cA);
            [branch] if (eB)
                cB = beside(false, frameB, qB, sc, zE, cB);
        }
    }
    // What B hides behind a part of the same thing: A alone shows it.
    if (v.w > 2.1 && v.w < 2.4 && inA)
    {
        visA = true;
        softA = 1.0;
        visB = false;
    }
    // Seen through a window: a pixel the two frames disagree on goes as what is behind the glass, where they then agree
    // better. (A bar of the window, or dirt on it, agrees as it is.)
    [branch] if (visA && visB && (flags & (F_CAMERA | F_NOGLASS)) == F_CAMERA)
    {
        const float3 d0 = abs(cA.rgb - cB.rgb);
        [branch] if (max(d0.r, max(d0.g, d0.b)) > 6.0)
        {
            const float2 zb = behind(c);
            [branch] if (zb.y > 0.0)
            {
                const float2 w = way(c / sc, v.xy, zb.x) * sc;
                const float2 a_ = c + t * w, b_ = c - (1.0 - t) * w;
                const float was = unlike(qA, qB), is_ = unlike(a_, b_);
                const float share = zb.y * (inside(a_) && inside(b_) ? saturate((was * 0.9 - is_) / (was * 0.3)) : 0.0);
                cA = lerp(cA, bilinear(frameA, a_), share);
                cB = lerp(cB, bilinear(frameB, b_), share);
                softA = lerp(softA, 1.0, share);
                qA = lerp(qA, a_, share);
                qB = lerp(qB, b_, share);
            }
        }
    }
    // near the edge of the frame a sample fades out, so the line where one frame stops having the scene does not show
    const float few = (flags & F_NOCORE) == 0u ? 200.0 : 48.0;
    const float fA = saturate(min(min(qA.x, lim.x - qA.x), min(qA.y - rows.x, rows.y - qA.y)) / few);
    const float fB = saturate(min(min(qB.x, lim.x - qB.x), min(qB.y - rows.z, rows.w - qB.y)) / few);
    const float shA = visA ? (1.0 - t) * softA * max(fA, 0.02) : 0.0;
    const float shB = visB ? t * max(fB, 0.02) * (1.0 - squeeze) : 0.0;
    // neither usable: if only one of the two samples is inside the frame, take that one
    const float wNone = inA != inB ? (inA ? 1.0 : 0.0) : 1.0 - t;
    const float wA = (shA + shB) > 0.0 ? shA / (shA + shB) : wNone;
    float4 o = cA * wA + cB * (1.0 - wA);
    // Does what A shows there stay in place on screen? By B's motion of that place. (A's own says how it went before A:
    // after a short frame, little, and a whole wall was taken for something that stays as the camera set off.)
    const bool stays = length(mB(int2(qA / sc))) < 0.2 * length(v.xy);
    const float4 a0 = fetch(frameA, p), b0 = fetch(frameB, p);
    const float3 dd = abs(a0.rgb - b0.rgb);
    const float du = max(dd.r, max(dd.g, dd.b));
    // Shading that stays in place on screen while the ground under it moves (the car's shadow, its contact strip): the
    // title's motion is the ground's, so the warp carries lit road into the shadow and the dark strip down the road.
    // Where only one frame gives the sample, or the two disagree, and the same place is about equally bright in both
    // real frames, take that place itself.
    [branch] if ((flags & F_NOSHADE) == 0u && length(m) > 1.0)
    {
        bool want = false, by_still = false; // (by_still: only beside something that stays)
        float kdis = 1.0;
        if (visA && visB && wA > 0.05 && wA < 0.95 && (flags & (F_NOCORE | F_NOBOTH)) == 0u)
        {
            // (Shading: the two disagree about the place around too. A door's handle, a poster's letters are a little off
            // from one frame to the next, and were taken away with the door's plain color.)
            const float3 dw3 = abs(cA.rgb - cB.rgb);
            kdis = saturate((max(dw3.r, max(dw3.g, dw3.b)) - 10.0) / 10.0);
            [branch] if (kdis > 0.0)
            {
                const float3 dl = abs(lp5(frameA, qA) - lp5(frameB, qB));
                kdis = min(kdis, saturate((max(dl.r, max(dl.g, dl.b)) - 10.0) / 10.0));
            }
            if (min(fA, fB) < 1.0)
                kdis = max(kdis, saturate((abs(wA - 0.5) * 2.0 - 0.1) / 0.8));
            want = kdis > 0.0;
            by_still = true;
        }
        else if (wA <= 0.05 && !hole && inA && inB)
        {
            want = !behindA && length(mA_land) * sc.x < 16.0;
            by_still = !stays;
        }
        else if (wA >= 0.95 && hole && !known && inA)
        {
            want = !inB;
            if (inB)
            {
                const float2 mBq = mB(int2(qB / sc));
                want = length(mBq - v.xy) < 0.35 * length(v.xy) + 2.0;
                // B moves faster there than the guess: followed with B's own motion, this place is past the frame edge
                if (!want && (flags & F_NOCORE) == 0u)
                {
                    const float2 u = c - (1.0 - t) * mBq * sc;
                    want = !within(false, u);
                }
            }
        }
        [branch] if (want)
        {
            const float3 A0 = lp5(frameA, float2(p)), B0 = lp5(frameB, float2(p));
            const float3 d0 = abs(A0 - B0);
            float kst = kdis * (1.0 - saturate((max(d0.r, max(d0.g, d0.b)) - 6.0) / 6.0));
            // (An area of it. As a head turns, its picture in the two frames is as bright by chance along a line, and
            // that line of the place's own color, hair, was drawn across the face.)
            [branch] if (kst > 0.0)
            {
                float alike = 0.0;
                [unroll] for (int k = 0; k < 8; ++k)
                {
                    const int2 q = p + int2(k == 0 || k == 1 || k == 7 ? 20 : k > 2 && k < 6 ? -20 : 0, k > 0 && k < 4 ? 20 : k > 4 ? -20 : 0);
                    const float3 e = abs(fetch(frameA, q).rgb - fetch(frameB, q).rgb);
                    alike += 1.0 - saturate((max(e.r, max(e.g, e.b)) - 8.0) / 8.0);
                }
                kst *= saturate((alike - 4.0) / 2.0);
                [branch] if (kst > 0.0 && by_still && !beside_still(c, m, v.z))
                    kst = 0.0;
            }
            if (kst > 0.0 && (flags & F_NOCORE) == 0u)
                o.rgb = lerp(o.rgb, a0.rgb * (1.0 - t) + b0.rgb * t, kst);
            else if (kst > 0.0)
            {
                const float3 Aw = lp5(frameA, qA), Bw = lp5(frameB, qB);
                o.rgb = clamp(o.rgb + kst * ((A0 * (1.0 - t) + B0 * t) - (Aw * wA + Bw * (1.0 - wA))), 0.0, 255.0);
            }
        }
    }
    // B's part is past the frame edge and A, where the sample lands, shows something that stands still on screen (the
    // car): neither frame has this place, so the same place in both
    if (offB && inA && stays && length(mA_land) * sc.x < 24.0 && length(mA_land - v.xy) > 0.6 * length(v.xy))
        o = a0 * (1.0 - t) + b0 * t;
    // a thin near thing (a pole, a wire) passing between its places in A and B: both frames show the far background
    const float z0 = min(meters(dA0), meters(rzB(r)));
    const bool thin = visA && visB && z0 > 15.0 && meters(v.z) < z0 * 0.9;
    // text that is not in the title's interface plane (subtitles): the place and at least three of its four neighbors
    // 2 px away unchanged between A and B
    bool text_here = false;
    [branch] if ((flags & F_APART) == 0u && du < 2.5 && length(m) > 2.0 && !thin)
    {
        int ns = 0;
        for (int k = 0; k < 4; ++k)
        {
            const int2 n = p + (k == 0 ? int2(2, 0) : k == 1 ? int2(-2, 0) : k == 2 ? int2(0, 2) : int2(0, -2));
            const float3 dn = abs(fetch(frameA, n).rgb - fetch(frameB, n).rgb);
            ns += max(dn.r, max(dn.g, dn.b)) < 2.5 ? 1 : 0;
        }
        text_here = ns >= 3;
    }
    if (text_here)
        o = (a0 + b0) * 0.5;
    // overlays the vectors do not describe: both warped samples valid but clearly disagreeing while the same place
    // barely changed -> the same place
    else if ((flags & F_APART) == 0u && visA && visB && !thin)
    {
        const float3 dwv = abs(cA.rgb - cB.rgb);
        const float dw = max(dwv.r, max(dwv.g, dwv.b));
        if (du < 0.25 * dw && du < 24.0 && dw > 48.0)
            o = a0 * (1.0 - t) + b0 * t;
    }
    outImg[p] = out_of(o.rgb, b0.a);
}
#endif
#endif
