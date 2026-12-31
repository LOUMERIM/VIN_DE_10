use super::*;
use windows::Win32::Foundation::HANDLE;
use windows::core::Interface;

mod queues;
#[cfg(feature = "diagnostics")]
mod replay;

#[test]
fn the_levels_halve_to_one_texel() {
    assert_eq!(level_sizes([768, 432]), [[768, 432], [384, 216], [192, 108], [96, 54], [48, 27], [24, 14], [12, 7]]);
    assert_eq!(level_sizes([1, 1]).len(), LEVELS + 1);
}

#[test]
fn rules_are_turned_off_by_name() {
    assert_eq!(switches_of(""), 0);
    assert_eq!(switches_of("nogap, mvflip,what"), 8 | 256);
}

thread_local! {
    /// While a test asks for it: the card's time behind each pass of a
    /// generation, and which pass it was.
    static MARKS: std::cell::RefCell<Option<(ID3D12QueryHeap, Vec<usize>)>> = const { std::cell::RefCell::new(None) };
}

/// `pass` is recorded ([`PASSES`]: the copies behind them; one more: what was
/// before the first).
pub(super) fn mark(list: &ID3D12GraphicsCommandList, pass: usize) {
    MARKS.with_borrow_mut(|marks| {
        if let Some((heap, passes)) = marks {
            // SAFETY: an open list and a live heap, which the test made large
            // enough.
            unsafe { list.EndQuery(&*heap, D3D12_QUERY_TYPE_TIMESTAMP, passes.len() as u32) };
            passes.push(pass);
        }
    });
}

/// One bench at a time. Windows' software adapter, which runs these tests
/// where there is no card, reads a null pointer of its own once a few queues
/// are at work together: 4 rounds of 6 here and the CI of v0.4.0 ended so
/// (2026-12-31), with nothing for the debug layer to say of us.
static BENCH: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A device, a list and what runs it.
struct Bench {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    ran: u64,
    _alone: std::sync::MutexGuard<'static, ()>,
}

impl Bench {
    fn new() -> Option<Bench> {
        let device = crate::host::host()?.device.clone();
        // (A test that failed says so itself.)
        let _alone = BENCH.lock().unwrap_or_else(|e| e.into_inner());
        let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
        // SAFETY: plain D3D12 object creation with valid descriptions.
        unsafe {
            let queue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
            let list = device.CreateCommandList(0, kind, &allocator, None).unwrap();
            let fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            Some(Bench { device: device.cast().unwrap(), queue, allocator, list, fence, ran: 0, _alone })
        }
    }

    /// Runs what the list holds, waits for it and opens the list again.
    fn run(&mut self) {
        // SAFETY: our own live objects; the list has run before it is reset.
        unsafe {
            self.list.Close().unwrap();
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().unwrap())]);
            self.ran += 1;
            self.queue.Signal(&self.fence, self.ran).unwrap();
            // (No event: the call returns when the fence is there.)
            self.fence.SetEventOnCompletion(self.ran, HANDLE::default()).unwrap();
            self.device.GetDeviceRemovedReason().unwrap();
            self.allocator.Reset().unwrap();
            self.list.Reset(&self.allocator, None).unwrap();
        }
    }

    /// A buffer the CPU writes (or reads), and its memory.
    fn buffer(&self, bytes: u64, read: bool) -> (ID3D12Resource, *mut u8) {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..texture_desc([1, 1], DXGI_FORMAT_UNKNOWN, D3D12_RESOURCE_FLAG_NONE)
        };
        let (kind, state) = if read {
            (D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST)
        } else {
            (D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_STATE_GENERIC_READ)
        };
        let mut made: Option<ID3D12Resource> = None;
        let mut at = std::ptr::null_mut();
        // SAFETY: plain creation of a buffer, mapped for its life.
        unsafe {
            let heap = D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() };
            self.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made).unwrap();
            let made = made.unwrap();
            made.Map(0, None, Some(&mut at)).unwrap();
            (made, at.cast())
        }
    }

    /// The first plane of `texture` as rows in a buffer: where, and its bytes
    /// in all.
    fn footprint(&self, texture: &ID3D12Resource) -> (D3D12_PLACED_SUBRESOURCE_FOOTPRINT, u64) {
        let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        let mut bytes = 0;
        // SAFETY: a live resource; plain query.
        unsafe {
            let desc = texture.GetDesc();
            self.device.GetCopyableFootprints(&desc, 0, 1, 0, Some(&mut footprint), None, None, Some(&mut bytes));
        }
        (footprint, bytes)
    }

    /// A texture with a 32-bit word for each texel, left in `state`; the buffer
    /// it comes from must live until the list has run.
    fn texture(
        &self,
        size: [u32; 2],
        (format, flags): (DXGI_FORMAT, D3D12_RESOURCE_FLAGS),
        state: D3D12_RESOURCE_STATES,
        texel: impl Fn(u32, u32) -> u32,
    ) -> (ID3D12Resource, ID3D12Resource) {
        let to = D3D12_RESOURCE_STATE_COPY_DEST;
        let texture = make_resource(&self.device, &texture_desc(size, format, flags), to, "a test texture").unwrap();
        let (footprint, bytes) = self.footprint(&texture);
        let (from, at) = self.buffer(bytes, false);
        for y in 0..size[1] {
            for x in 0..size[0] {
                // SAFETY: within the footprint's rows, in a mapped buffer.
                unsafe { at.add((y * footprint.Footprint.RowPitch + x * 4) as usize).cast::<u32>().write(texel(x, y)) };
            }
        }
        self.copy(&place(&texture), &rows(&from, footprint));
        // SAFETY: an open list and a live resource in that state.
        unsafe { self.list.ResourceBarrier(&[transition(&texture, to, state)]) };
        (texture, from)
    }

    fn copy(&self, to: &D3D12_TEXTURE_COPY_LOCATION, from: &D3D12_TEXTURE_COPY_LOCATION) {
        // SAFETY: an open list; live resources in the states of a copy.
        unsafe { self.list.CopyTextureRegion(to, 0, 0, 0, from, None) };
    }

    /// The texels of `texture` (in the state of unordered access).
    fn read(&mut self, texture: &ID3D12Resource, size: [u32; 2]) -> Vec<u32> {
        let (footprint, bytes) = self.footprint(texture);
        let (to, at) = self.buffer(bytes, true);
        let written = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        // SAFETY: an open list and a live resource in that state.
        unsafe { self.list.ResourceBarrier(&[transition(texture, written, copied)]) };
        self.copy(&rows(&to, footprint), &place(texture));
        // SAFETY: as above.
        unsafe { self.list.ResourceBarrier(&[transition(texture, copied, written)]) };
        self.run();
        (0..size[0] * size[1])
            .map(|i| {
                let (x, y) = (i % size[0], i / size[0]);
                // SAFETY: within the footprint's rows, in a mapped buffer.
                unsafe { at.add((y * footprint.Footprint.RowPitch + x * 4) as usize).cast::<u32>().read() }
            })
            .collect()
    }

    fn output(&self, size: [u32; 2], format: DXGI_FORMAT, time: f32) -> Output {
        let desc = texture_desc(size, format, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        let state = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        Output { picture: make_resource(&self.device, &desc, state, "a generated frame").unwrap(), time }
    }
}

fn place(texture: &ID3D12Resource) -> D3D12_TEXTURE_COPY_LOCATION {
    D3D12_TEXTURE_COPY_LOCATION {
        pResource: std::mem::ManuallyDrop::new(Some(texture.clone())),
        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
    }
}

fn rows(buffer: &ID3D12Resource, footprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT) -> D3D12_TEXTURE_COPY_LOCATION {
    D3D12_TEXTURE_COPY_LOCATION {
        pResource: std::mem::ManuallyDrop::new(Some(buffer.clone())),
        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
    }
}

const RED: u32 = 0xff00_00ff;

/// What stands still behind: stripes of two greys, 32 pixels wide.
fn behind(x: u32) -> u32 {
    if x % 64 < 32 { 0xff3c_3c3c } else { 0xff5a_5a5a }
}

/// A scene in the title's formats and sizes: a red square, near, whose left
/// edge is `at` (picture pixels), over stripes, far; its motion vectors say it
/// was `moved` render pixels to the left in the frame before (32 or none).
struct Scene {
    picture: ID3D12Resource,
    depth: ID3D12Resource,
    vectors: ID3D12Resource,
    _from: [ID3D12Resource; 3],
}

impl Scene {
    fn new(bench: &Bench, size: [u32; 2], render: [u32; 2], at: u32, moved: bool) -> Scene {
        let square = move |x: u32, y: u32| (at..at + 100).contains(&x) && (140..240).contains(&y);
        // The render size's texel, by its middle in the picture.
        let coarse = move |x: u32, y: u32| square((x * 5 + 2) / 2, (y * 5 + 2) / 2);
        assert_eq!([render[0] * 5, render[1] * 5], [size[0] * 2, size[1] * 2]);
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
            if square(x, y) { RED } else { behind(x) }
        });
        let (depth, b) = bench.texture(
            render,
            (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL),
            copied,
            |x, y| if coarse(x, y) { 0.05f32 } else { 0.005 }.to_bits(),
        );
        // (Two half floats: 0xd000 is -32.)
        let (vectors, c) = bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |x, y| {
            if moved && coarse(x, y) { 0x0000_d000 } else { 0 }
        });
        Scene { picture, depth, vectors, _from: [a, b, c] }
    }

    fn frame<'a>(&'a self, render: [u32; 2], outputs: &'a [Output]) -> Frame<'a> {
        Frame {
            picture: &self.picture,
            outputs,
            render,
            vectors_scale: [1.0, 1.0],
            planes: [0.1, 10_000.0],
            depth_inverted: true,
            reset: false,
            apart: false,
            camera: None,
        }
    }
}

#[test]
fn a_generated_frame_shows_things_where_they_are_at_its_time() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640, 360], [256, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let context = Context::make(&bench.device, size, format, render).unwrap();
    let before = Scene::new(&bench, size, render, 200, false);
    let after = Scene::new(&bench, size, render, 280, true);
    bench.run();

    // Nothing before the first frame: what is generated is that frame.
    let first = [bench.output(size, format, 0.5)];
    context.take(&bench.list, &before.depth, &before.vectors).unwrap();
    context.generate(&bench.list, &before.frame(render, &first)).unwrap();
    bench.run();
    let shown = bench.read(&first[0].picture, size);
    let texel = |shown: &[u32], x: u32, y: u32| shown[(y * size[0] + x) as usize];
    for (x, y) in [(10, 10), (199, 190), (200, 190), (299, 190), (300, 190)] {
        let wanted = if (200..300).contains(&x) && y == 190 { RED } else { behind(x) };
        assert_eq!(texel(&shown, x, y), wanted, "first frame at {x},{y}");
    }

    // Between the two the square is on its way, and what it left and has not
    // reached yet shows what is behind it.
    let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
    context.take(&bench.list, &after.depth, &after.vectors).unwrap();
    context.generate(&bench.list, &after.frame(render, &times)).unwrap();
    bench.run();
    let near = |a: u32, b: u32| (0..4).all(|c| ((a >> (8 * c)) & 255).abs_diff((b >> (8 * c)) & 255) <= 2);
    let (mut wrong, mut looked) = (0, 0);
    for output in &times {
        let shown = bench.read(&output.picture, size);
        let left = 200 + (80.0 * output.time) as u32;
        // (6 pixels at the square's edges and 3 at the stripes' are left out:
        // the depth is 2.5 times coarser than the picture.)
        let edge = |x: u32, e: u32| x.abs_diff(e) < 6;
        for y in (0..size[1]).filter(|&y| !edge(y, 140) && !edge(y, 240)) {
            for x in (0..size[0]).filter(|&x| !edge(x, left) && !edge(x, left + 100) && (3..29).contains(&(x % 32))) {
                let inside = (left..left + 100).contains(&x) && (140..240).contains(&y);
                let wanted = if inside { RED } else { behind(x) };
                looked += 1;
                if !near(texel(&shown, x, y), wanted) {
                    if wrong < 8 {
                        eprintln!("t {} at {x},{y}: {:08x}, not {wanted:08x}", output.time, texel(&shown, x, y));
                    }
                    wrong += 1;
                }
            }
        }
    }
    eprintln!("{wrong} of {looked} texels wrong");
    // A few at the corners may be.
    assert!(wrong * 1000 < looked, "{wrong} of {looked} texels wrong");
}

/// A half float's bits, for the values a motion vector has here.
fn half(v: f32) -> u32 {
    if v == 0.0 {
        return 0;
    }
    let bits = v.to_bits();
    let exponent = (bits >> 23 & 255) as i32 - 127 + 15;
    assert!((1..31).contains(&exponent), "{v}");
    bits >> 16 & 0x8000 | (exponent as u32) << 10 | bits >> 13 & 0x3ff
}

/// A near thing three times as large in the frame before: on its way its
/// texels are up to two and a half apart, and nothing behind it is to be seen
/// between them.
#[test]
fn a_thing_that_gets_smaller_has_no_cracks() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let context = Context::make(&bench.device, size, format, render).unwrap();
    let middle = [320.0f32, 180.0];
    // A square of `half_side` picture pixels to either side of the middle.
    let scene = |half_side: f32, grew: f32| {
        let of = move |x: f32, y: f32| (x - middle[0]).abs() < half_side && (y - middle[1]).abs() < half_side;
        let at = |x: u32, y: u32| (x as f32 + 0.5, y as f32 + 0.5);
        let coarse = move |x: u32, y: u32| ((x as f32 + 0.5) * 2.5, (y as f32 + 0.5) * 2.5);
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
            let (px, py) = at(x, y);
            if of(px, py) { RED } else { behind(x) }
        });
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) = bench.texture(render, depths, copied, |x, y| {
            let (px, py) = coarse(x, y);
            if of(px, py) { 0.05f32 } else { 0.005 }.to_bits()
        });
        let (vectors, c) = bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |x, y| {
            let (px, py) = coarse(x, y);
            if !of(px, py) {
                return 0;
            }
            let [mx, my] = [(px - middle[0]) / 2.5 * grew, (py - middle[1]) / 2.5 * grew];
            half(mx) | half(my) << 16
        });
        Scene { picture, depth, vectors, _from: [a, b, c] }
    };
    let (before, after) = (scene(120.0, 0.0), scene(40.0, 2.0));
    bench.run();
    context.take(&bench.list, &before.depth, &before.vectors).unwrap();
    context.generate(&bench.list, &before.frame(render, &[])).unwrap();
    bench.run();
    let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
    context.take(&bench.list, &after.depth, &after.vectors).unwrap();
    context.generate(&bench.list, &after.frame(render, &times)).unwrap();
    bench.run();
    for output in &times {
        let shown = bench.read(&output.picture, size);
        // (8 pixels at its edge are left out: three render texels.)
        let side = 40.0 * (1.0 + 2.0 * (1.0 - output.time)) - 8.0;
        let (mut cracks, mut looked) = (0, 0);
        for y in 0..size[1] {
            for x in 0..size[0] {
                if (x as f32 + 0.5 - middle[0]).abs() < side && (y as f32 + 0.5 - middle[1]).abs() < side {
                    looked += 1;
                    let texel = shown[(y * size[0] + x) as usize];
                    cracks += u32::from(texel & 0xff < 0xf0 || texel >> 8 & 0xff > 0x10);
                }
            }
        }
        eprintln!("t {}: {cracks} of {looked} texels are not the thing's", output.time);
        assert!(cracks * 1000 < looked, "t {}: {cracks} of {looked} texels show what is behind", output.time);
    }
}

/// Between a cutscene's black bars a wall with stripes across goes up (or down) 40 picture pixels: what comes out from under a bar has the
/// wall's color, not the bar's, and the bars stay as they are. The title marks whole tiles of 8 render pixels of a bar
/// (here 28 pixels wide, the first tile 20) and no more.
#[test]
fn what_comes_from_under_a_bar_is_not_black() {
    const BLACK: u32 = 0xff00_0000;
    const BAR: u32 = 28;
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let in_bar = move |y: u32| y < BAR || y >= size[1] - BAR;
    let scene = |bench: &Bench, vector: f32| {
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let marked = move |y: u32| y < 8 || y >= render[1] - 8;
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |_, y| {
            if in_bar(y) { BLACK } else { behind((640.0 + y as f32 + vector * 2.5) as u32) }
        });
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) =
            bench.texture(render, depths, copied, |_, y| if marked(y) { 1.0f32 } else { 0.05 }.to_bits());
        // (0xf0e2 is -10000.)
        let (vectors, c) = bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |_, y| {
            if marked(y) { 0xf0e2_f0e2 } else { half(vector) << 16 }
        });
        Scene { picture, depth, vectors, _from: [a, b, c] }
    };
    for vector in [16.0, -16.0] {
        let context = Context::make(&bench.device, size, format, render).unwrap();
        let (before, after) = (scene(&bench, 0.0), scene(&bench, vector));
        bench.run();
        context.take(&bench.list, &before.depth, &before.vectors).unwrap();
        context.generate(&bench.list, &before.frame(render, &[])).unwrap();
        bench.run();
        let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
        context.take(&bench.list, &after.depth, &after.vectors).unwrap();
        context.generate(&bench.list, &after.frame(render, &times)).unwrap();
        bench.run();
        for output in &times {
            let shown = bench.read(&output.picture, size);
            let light = |x: u32, y: u32| shown[(y * size[0] + x) as usize] & 0xff;
            let count = |rows: &dyn Fn(u32) -> bool, wrong: &dyn Fn(u32) -> bool| {
                let texels = (0..size[1]).filter(|&y| rows(y)).flat_map(|y| (0..size[0]).map(move |x| (x, y)));
                texels.filter(|&(x, y)| wrong(light(x, y))).count()
            };
            let black = count(&|y| !in_bar(y), &|light| light < 0x38);
            let lit = count(&in_bar, &|light| light > 2);
            eprintln!("vector {vector}, t {}: {black} black texels between the bars, {lit} lit ones in them", output.time);
            assert_eq!((black, lit), (0, 0), "vector {vector}, t {}", output.time);
        }
    }
}

/// A car that stays in place on screen, its shadow in front of it, and the road going by under both, 40 picture pixels
/// a frame: the shadow stays, though the road's motion says that its texels come from where there is none. At speed,
/// and as the car sets off.
#[test]
fn a_shadow_stays_with_the_car_that_casts_it() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let car = |x: u32, y: u32| (220..420).contains(&x) && (120..200).contains(&y);
    let shadow = |x: u32, y: u32| (220..420).contains(&x) && (200..260).contains(&y);
    let scene = |bench: &Bench, went: f32, vector: f32| {
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let coarse = move |x: u32, y: u32| car((x * 5 + 2) / 2, (y * 5 + 2) / 2);
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
            let road = if (y as f32 + 640.0 - went) as u32 % 16 < 8 { 0x90 } else { 0x98 };
            let road = if shadow(x, y) { road / 3 } else { road };
            if car(x, y) { RED } else { 0xff00_0000 | road << 16 | road << 8 | road }
        });
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) =
            bench.texture(render, depths, copied, |x, y| if coarse(x, y) { 0.02f32 } else { 0.0195 }.to_bits());
        let (vectors, c) = bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |x, y| {
            if coarse(x, y) { 0 } else { half(vector) << 16 }
        });
        Scene { picture, depth, vectors, _from: [a, b, c] }
    };
    for first in [-16.0, 0.0] {
        let context = Context::make(&bench.device, size, format, render).unwrap();
        let (before, after) = (scene(&bench, 0.0, first), scene(&bench, 40.0, -16.0));
        bench.run();
        context.take(&bench.list, &before.depth, &before.vectors).unwrap();
        context.generate(&bench.list, &before.frame(render, &[])).unwrap();
        bench.run();
        let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
        context.take(&bench.list, &after.depth, &after.vectors).unwrap();
        context.generate(&bench.list, &Frame { apart: true, ..after.frame(render, &times) }).unwrap();
        bench.run();
        for output in &times {
            let shown = bench.read(&output.picture, size);
            let light = |x: u32, y: u32| shown[(y * size[0] + x) as usize] & 0xff;
            // (4 pixels at the shadow's sides and at the car are left out.)
            let texels = |rows: std::ops::Range<u32>| rows.flat_map(|y| (224..416).map(move |x| (x, y)));
            let lit = texels(204..256).filter(|&(x, y)| light(x, y) > 0x50).count();
            let dark = texels(264..320).filter(|&(x, y)| light(x, y) < 0x70).count();
            let t = output.time;
            eprintln!("first {first}, t {t}: {lit} of 9984 texels of the shadow lit, {dark} of 10752 of the road dark");
            assert!(lit < 100 && dark < 100, "first {first}, t {t}: {lit} lit, {dark} dark");
        }
    }
}

/// A wall with dark marks on it stood still, and goes 40 picture pixels to the left from one frame to the next. Its own
/// motion of the frame before says that it stays; the marks are on their way all the same, not left where the wall is
/// as bright in both frames.
#[test]
fn a_wall_that_sets_off_takes_its_marks_along() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let mark = |x: f32, y: u32| (x + 640.0) as u32 % 100 < 20 && y % 60 < 40;
    let scene = |bench: &Bench, went: f32, vector: f32| {
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
            if mark(x as f32 + went, y) { 0xff30_3030 } else { 0xff90_9090 }
        });
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) = bench.texture(render, depths, copied, |_, _| 0.02f32.to_bits());
        let (vectors, c) = bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |_, _| half(vector));
        Scene { picture, depth, vectors, _from: [a, b, c] }
    };
    let context = Context::make(&bench.device, size, format, render).unwrap();
    let (before, after) = (scene(&bench, 0.0, 0.0), scene(&bench, 40.0, 16.0));
    bench.run();
    context.take(&bench.list, &before.depth, &before.vectors).unwrap();
    context.generate(&bench.list, &before.frame(render, &[])).unwrap();
    bench.run();
    let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
    context.take(&bench.list, &after.depth, &after.vectors).unwrap();
    context.generate(&bench.list, &Frame { apart: true, ..after.frame(render, &times) }).unwrap();
    bench.run();
    for output in &times {
        let shown = bench.read(&output.picture, size);
        let (mut wrong, mut looked) = (0, 0);
        // (What comes in at the right is in the second frame alone.)
        for (x, y) in (4..size[1] - 4).flat_map(|y| (4..size[0] - 44).map(move |x| (x, y))) {
            let at = |dx: f32| mark(x as f32 + 40.0 * output.time + dx, y);
            if at(-2.0) != at(2.0) {
                continue;
            }
            looked += 1;
            wrong += u32::from((shown[(y * size[0] + x) as usize] & 0xff < 0x60) != at(0.0));
        }
        eprintln!("t {}: {wrong} of {looked} texels wrong", output.time);
        assert!(wrong * 1000 < looked, "t {}: {wrong} of {looked} texels wrong", output.time);
    }
}

/// A near thing that turns: its left part goes 50 picture pixels to the right, its right part 20 to the left, and what is
/// between them in the frame before, 60 wide, is behind the left part in the new one. On its way it is seen where it
/// opens, not the wall (that stands still, or goes 200 to the left and has its own texels there).
#[test]
fn what_a_turning_thing_hides_of_itself_is_seen_on_its_way() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    // The color, the depth and the vector of a place, in picture pixels.
    let at = |x: f32, y: f32, t: f32, wall: f32| {
        let (left, right) = (x - 50.0 * t, x + 20.0 * t);
        match (100.0..260.0).contains(&y) {
            true if (200.0..300.0).contains(&left) => (0xff20_20c0u32, 0.05f32, -50.0),
            true if (300.0..360.0).contains(&right) => (0xff20_c020, 0.049, 20.0),
            true if (360.0..420.0).contains(&right) => (0xffc0_2020, 0.049, 20.0),
            _ => (0xff30_3030, 0.01, wall),
        }
    };
    for wall in [0.0, 200.0] {
        let scene = |bench: &Bench, t: f32| {
            let none = D3D12_RESOURCE_FLAG_NONE;
            let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
            let coarse = |x: u32, y: u32| at((x as f32 + 0.5) * 2.5, (y as f32 + 0.5) * 2.5, t, wall);
            let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
                at(x as f32 + 0.5, y as f32 + 0.5, t, wall).0
            });
            let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
            let (depth, b) = bench.texture(render, depths, copied, |x, y| coarse(x, y).1.to_bits());
            let (vectors, c) =
                bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |x, y| half(coarse(x, y).2 / 2.5));
            Scene { picture, depth, vectors, _from: [a, b, c] }
        };
        let context = Context::make(&bench.device, size, format, render).unwrap();
        let mut still = [[0.0; 4]; 4];
        (0..4).for_each(|i| still[i][i] = 1.0);
        still[3][0] = wall / 2.5;
        let (before, after) = (scene(&bench, 0.0), scene(&bench, 1.0));
        bench.run();
        context.take(&bench.list, &before.depth, &before.vectors).unwrap();
        context.generate(&bench.list, &Frame { camera: Some(still), ..before.frame(render, &[]) }).unwrap();
        bench.run();
        let times = [0.25, 0.5].map(|t| bench.output(size, format, t));
        context.take(&bench.list, &after.depth, &after.vectors).unwrap();
        let shown = Frame { camera: Some(still), apart: true, ..after.frame(render, &times) };
        context.generate(&bench.list, &shown).unwrap();
        bench.run();
        for output in &times {
            let (t, shown) = (output.time, bench.read(&output.picture, size));
            let open = (306.0 + 50.0 * t) as u32..(354.0 - 20.0 * t) as u32;
            let (mut wrong, mut looked) = (0, 0);
            for (x, y) in (106..254).flat_map(|y| open.clone().map(move |x| (x, y))) {
                let c = shown[(y * size[0] + x) as usize];
                looked += 1;
                wrong += u32::from(c >> 8 & 0xff < 0xa0 || c & 0xff > 0x40);
            }
            eprintln!("wall {wall}, t {t}: {wrong} of {looked} texels wrong");
            assert!(wrong * 50 < looked, "wall {wall}, t {t}: {wrong} of {looked} texels wrong");
        }
    }
}

/// A ceiling seen at a flat angle, each row of it a tenth farther than the one below, that goes up 11 picture pixels while
/// the light on it gets brighter: on its way it is as bright in one row as in the next, not the one frame's in a row and
/// both frames' in another.
#[test]
fn a_ceiling_seen_at_a_flat_angle_has_no_rows() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let went = 4.4;
    let scene = |bench: &Bench, color: u32, up: f32| {
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |_, _| color);
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) = bench.texture(render, depths, copied, |_, y| {
            (0.5 * 1.1f32.powf(y as f32 + 0.5 + up - 150.0)).to_bits()
        });
        let (vectors, c) =
            bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |_, _| half(went) << 16);
        Scene { picture, depth, vectors, _from: [a, b, c] }
    };
    let context = Context::make(&bench.device, size, format, render).unwrap();
    let (before, after) = (scene(&bench, 0xff60_6060, 0.0), scene(&bench, 0xff90_9090, went));
    bench.run();
    context.take(&bench.list, &before.depth, &before.vectors).unwrap();
    context.generate(&bench.list, &before.frame(render, &[])).unwrap();
    bench.run();
    let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
    context.take(&bench.list, &after.depth, &after.vectors).unwrap();
    context.generate(&bench.list, &Frame { apart: true, ..after.frame(render, &times) }).unwrap();
    bench.run();
    for output in &times {
        let (t, shown) = (output.time, bench.read(&output.picture, size));
        let light = |y: u32| (shown[(y * size[0] + 320) as usize] & 0xff) as i32;
        let steps = (30..330).filter(|&y| (light(y) - light(y + 1)).abs() > 6).count();
        eprintln!("t {t}: {steps} of 300 rows unlike the next");
        assert!(steps < 3, "t {t}: {steps} rows");
    }
}

/// The camera goes round a near thing: the wall behind goes `WALL` picture pixels to the left between the two frames,
/// the thing `THING` and the poles between the two `POLES`. What the wall is, at any place of it, says where one is.
mod turn {
    use super::*;

    pub(super) const WALL: f32 = 100.0;
    pub(super) const THING: f32 = 20.0;
    const NEAR: f32 = 0.2;
    const FAR: f32 = 0.02;
    const MIDDLE: f32 = 0.08;
    const POLES: f32 = WALL + (THING - WALL) * (MIDDLE - FAR) / (NEAR - FAR);

    /// How far a picture pixel is inside a pole (below 0: outside), poles or none.
    pub(super) fn in_pole(x: f32, t: f32, poles: bool) -> f32 {
        if poles { 14.0 - ((x + POLES * t).rem_euclid(116.0) - 58.0).abs() } else { -100.0 }
    }

    /// The depth and the motion in picture pixels.
    fn at(x: f32, y: f32, t: f32, poles: bool) -> (f32, f32) {
        if inside(x, y, t) > 0.0 {
            (NEAR, THING)
        } else if in_pole(x, t, poles) > 0.0 {
            (MIDDLE, POLES)
        } else {
            (FAR, WALL)
        }
    }

    fn wall(u: f32, y: f32) -> [f32; 3] {
        [100.0 + 60.0 * (u / 19.0).sin(), 100.0 + 60.0 * (u / 47.0 + 1.0).sin(), 90.0 + 60.0 * (y / 31.0).sin()]
    }

    /// How far a picture pixel is inside the thing at a time from 0 to 1 (below 0: outside), an ellipse.
    pub(super) fn inside(x: f32, y: f32, t: f32) -> f32 {
        let (dx, dy) = ((x - (330.0 - THING * t)) / 90.0, (y - 200.0) / 130.0);
        (1.0 - (dx * dx + dy * dy).sqrt()) * 90.0
    }

    pub(super) fn color(x: f32, y: f32, t: f32, poles: bool) -> [f32; 3] {
        match at(x, y, t, poles).0 {
            NEAR => [230.0, 40.0, 30.0],
            MIDDLE => [20.0, 30.0, 200.0 + 40.0 * (y / 25.0).sin()],
            _ => wall(x + WALL * t, y),
        }
    }

    /// How far a picture pixel is inside the window of a near wall (below 0: outside, or on the window's bar).
    pub(super) fn in_window(x: f32, y: f32, t: f32) -> f32 {
        let x = x + THING * t;
        (160.0 - (x - 330.0).abs()).min(110.0 - (y - 180.0).abs()).min((x - 330.0).abs() - 3.0)
    }

    /// A near wall with a window in it, and what is behind.
    pub(super) fn pane(x: f32, y: f32, t: f32) -> [f32; 3] {
        if in_window(x, y, t) > 0.0 { wall(x + WALL * t, y) } else { [40.0, 50.0, 60.0 + 20.0 * (y / 25.0).sin()] }
    }

    /// The near wall with its window: the depth and the vectors are the glass's.
    pub(super) fn window(bench: &Bench, [size, render]: [[u32; 2]; 2], t: f32) -> Scene {
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
            let [r, g, b] = pane(x as f32 + 0.5, y as f32 + 0.5, t).map(|c| c.round() as u32);
            0xff00_0000 | b << 16 | g << 8 | r
        });
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) = bench.texture(render, depths, copied, |_, _| NEAR.to_bits());
        let (vectors, c) =
            bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |_, _| half(THING / 2.5));
        Scene { picture, depth, vectors, _from: [a, b, c] }
    }

    /// The camera's way that goes with both (it goes round the thing), `times` as far.
    pub(super) fn camera(times: f32) -> [[f32; 4]; 4] {
        let by_depth = (THING - WALL) / (NEAR - FAR);
        let all = WALL - FAR * by_depth;
        let [by_depth, all] = [by_depth, all].map(|x| x / 2.5 * times);
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [by_depth, 0.0, 1.0, 0.0], [all, 0.0, 0.0, 1.0]]
    }

    /// The frame at time 0 or 1, its vectors `vectors` times what the things moved between the two.
    pub(super) fn scene(bench: &Bench, [size, render]: [[u32; 2]; 2], t: f32, vectors: f32, poles: bool) -> Scene {
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let coarse = |x: u32, y: u32| ((x as f32 + 0.5) * 2.5, (y as f32 + 0.5) * 2.5);
        let (picture, a) = bench.texture(size, (DXGI_FORMAT_R8G8B8A8_UNORM, none), REST, |x, y| {
            let [r, g, b] = color(x as f32 + 0.5, y as f32 + 0.5, t, poles).map(|c| c.round() as u32);
            0xff00_0000 | b << 16 | g << 8 | r
        });
        let depths = (DXGI_FORMAT_R32G8X24_TYPELESS, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
        let (depth, b) = bench.texture(render, depths, copied, |x, y| {
            let (px, py) = coarse(x, y);
            at(px, py, t, poles).0.to_bits()
        });
        let (vectors, c) = bench.texture(render, (DXGI_FORMAT_R16G16_FLOAT, none), copied, |x, y| {
            let (px, py) = coarse(x, y);
            half(at(px, py, t, poles).1 / 2.5 * vectors)
        });
        Scene { picture, depth, vectors, _from: [a, b, c] }
    }
}

/// What the near thing covers on the way is taken from the frame before, also where the camera turned slower or
/// faster into that frame than out of it: its own vectors say how far things went before it, not after.
#[test]
fn what_a_near_thing_covers_is_the_wall_behind_it() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let turns = [1.0f32, 0.5, 0.0, 1.8, -0.5];
    // (Between poles too the camera has to say it; from around a gap it is only guessed.)
    let mut worst = [0; 4];
    for (before_it, kind) in turns.into_iter().flat_map(|b| (0..4usize).map(move |k| (b, k))) {
        let (camera, poles) = (kind & 1 != 0, kind & 2 != 0);
        let context = Context::make(&bench.device, size, format, render).unwrap();
        let before = turn::scene(&bench, [size, render], 0.0, before_it, poles);
        let after = turn::scene(&bench, [size, render], 1.0, 1.0, poles);
        bench.run();
        context.take(&bench.list, &before.depth, &before.vectors).unwrap();
        let way = |times: f32| camera.then(|| turn::camera(times));
        context.generate(&bench.list, &Frame { camera: way(before_it), ..before.frame(render, &[]) }).unwrap();
        bench.run();
        let times = [0.25, 0.5, 0.75].map(|t| bench.output(size, format, t));
        context.take(&bench.list, &after.depth, &after.vectors).unwrap();
        context.generate(&bench.list, &Frame { camera: way(1.0), ..after.frame(render, &times) }).unwrap();
        bench.run();
        for output in &times {
            let shown = bench.read(&output.picture, size);
            let (mut wrong, mut looked, mut far) = (0u32, 0u32, 0f32);
            for y in 0..size[1] {
                // (Not what neither frame has: the wall at either side.)
                for x in 110..size[0] - 110 {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let edge = turn::inside(px, py, output.time).abs() < 6.0;
                    if edge || turn::in_pole(px, output.time, poles).abs() < 6.0 {
                        continue;
                    }
                    let is = shown[(y * size[0] + x) as usize];
                    let wanted = turn::color(px, py, output.time, poles);
                    let off = (0..3).map(|c| ((is >> (8 * c) & 255) as f32 - wanted[c as usize]).abs()).fold(0.0, f32::max);
                    looked += 1;
                    wrong += u32::from(off > 16.0);
                    far = far.max(off);
                }
            }
            eprintln!("vectors before x{before_it}, camera {camera}, poles {poles}, t {}: {wrong} of {looked} texels wrong, by {far:.0} at most", output.time);
            worst[kind] = worst[kind].max(wrong * 10_000 / looked);
        }
    }
    eprintln!("worst of 10,000 texels: {worst:?}");
    // (Without poles 1,022 before `around` in the shader, and 11 with steady vectors: a line along the thing's edge.)
    assert!(worst[0] < 30 && worst[1] < 30 && worst[3] < 60, "{worst:?} of 10,000 texels wrong");
}

/// What is seen through a window goes as what is behind it, not as the glass, whose depth and vectors the title gives.
#[test]
fn what_is_behind_a_window_is_seen_once() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([640u32, 360], [256u32, 144], DXGI_FORMAT_R8G8B8A8_UNORM);
    let mut worst = [[0; 2]; 2];
    for camera in [false, true] {
        let context = Context::make(&bench.device, size, format, render).unwrap();
        let [before, after] = [0.0, 1.0].map(|t| turn::window(&bench, [size, render], t));
        bench.run();
        let way = camera.then(|| turn::camera(1.0));
        context.take(&bench.list, &before.depth, &before.vectors).unwrap();
        context.generate(&bench.list, &Frame { camera: way, ..before.frame(render, &[]) }).unwrap();
        bench.run();
        let times = [0.33, 0.67].map(|t| bench.output(size, format, t));
        context.take(&bench.list, &after.depth, &after.vectors).unwrap();
        context.generate(&bench.list, &Frame { camera: way, ..after.frame(render, &times) }).unwrap();
        bench.run();
        for output in &times {
            let shown = bench.read(&output.picture, size);
            // (In the window; on the near wall and its bar.)
            let mut seen = [[0u32; 2]; 2];
            for (x, y) in (0..size[1]).flat_map(|y| (110..size[0] - 110).map(move |x| (x, y))) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let deep = turn::in_window(px, py, output.time);
                // (At the window's rim what is behind it is in one of the two frames only.)
                if (0.0..28.0).contains(&deep) || (-1.0..0.0).contains(&deep) {
                    continue;
                }
                let is = shown[(y * size[0] + x) as usize];
                let wanted = turn::pane(px, py, output.time);
                let off = (0..3).map(|c| ((is >> (8 * c) & 255) as f32 - wanted[c as usize]).abs()).fold(0.0, f32::max);
                let of = &mut seen[usize::from(deep < 0.0)];
                of[0] += u32::from(off > 16.0);
                of[1] += 1;
            }
            eprintln!("camera {camera}, t {}: wrong of looked {seen:?} (window, near wall)", output.time);
            for (worst, [wrong, looked]) in worst[usize::from(camera)].iter_mut().zip(seen) {
                *worst = (*worst).max(wrong * 1000 / looked);
            }
        }
    }
    eprintln!("worst of 1,000 texels: {worst:?}");
    // (930 without the rule, 173 with it.)
    assert!(worst[0][0] > 300, "the scene does not show the fault: {worst:?}");
    assert!(worst[1][0] < 250 && worst[1][1] < 10, "{worst:?} of 1,000 texels wrong");
}

/// `cargo test -p victory-gpu --lib mvfg -- --ignored --nocapture`: what the
/// card takes for a frame of the size shown, by its own clock.
#[test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
fn what_a_generated_frame_costs() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (size, render, format) = ([1920, 1080], [768, 432], DXGI_FORMAT_R8G8B8A8_UNORM);
    let context = Context::make(&bench.device, size, format, render).unwrap();
    let scenes = [Scene::new(&bench, size, render, 200, false), Scene::new(&bench, size, render, 280, true)];
    let outputs = [0.33, 0.67].map(|t| bench.output(size, format, t));
    bench.run();
    let (times, at) = bench.buffer(16, true);
    // SAFETY: plain creation; the heap is live while the lists run.
    let (heap, second): (ID3D12QueryHeap, u64) = unsafe {
        let mut heap = None;
        let desc = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 };
        bench.device.CreateQueryHeap(&desc, &mut heap).unwrap();
        (heap.unwrap(), bench.queue.GetTimestampFrequency().unwrap())
    };
    // (The camera stands still, and so does all but the square.)
    let still = std::array::from_fn(|r| std::array::from_fn(|c| f32::from(u8::from(r == c))));
    let kinds = [None, Some(still)].into_iter().flat_map(|camera| (0..=outputs.len()).map(move |count| (count, camera)));
    for (count, camera) in kinds {
        let mut took = Vec::new();
        for i in 0..60 {
            let scene = &scenes[i % 2];
            // SAFETY: an open list and live objects; the buffer is read once
            // the list has run.
            unsafe {
                bench.list.EndQuery(&heap, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                context.take(&bench.list, &scene.depth, &scene.vectors).unwrap();
                context.generate(&bench.list, &Frame { camera, ..scene.frame(render, &outputs[..count]) }).unwrap();
                bench.list.EndQuery(&heap, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                bench.list.ResolveQueryData(&heap, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &times, 0);
                bench.run();
                let [from, to] = at.cast::<[u64; 2]>().read();
                took.push((to - from) as f64 * 1000.0 / second as f64);
            }
        }
        took.sort_by(f64::total_cmp);
        let with = if camera.is_some() { "with the camera" } else { "without" };
        eprintln!("{count} generated {with}: {:.2} ms (median of 60, {:.2} to {:.2})", took[30], took[3], took[56]);
    }
}
