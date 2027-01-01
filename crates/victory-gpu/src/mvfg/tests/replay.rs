//! The generator's pictures made again from what `VICTORY_MVFG_KEEP` kept.

use super::super::kept::HEAD;
use super::*;

/// A frame kept in play, on the card again.
struct Kept {
    picture: ID3D12Resource,
    depth: ID3D12Resource,
    vectors: ID3D12Resource,
    head: Vec<u32>,
    /// What the textures come from, until the bench has run.
    _from: [ID3D12Resource; 3],
}

impl Kept {
    /// The file's, if there is one; on the card once the bench has run.
    fn load(bench: &Bench, path: &str) -> Option<Kept> {
        Kept::load_as(bench, path, Inputs::Kept)
    }

    /// The same with other depth and motion vectors.
    fn load_as(bench: &Bench, path: &str, inputs: Inputs) -> Option<Kept> {
        let file = std::fs::read(path).ok()?;
        let head: Vec<u32> =
            file[..HEAD * 4].chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
        let texture = |i: usize, flags, state| {
            let (pitch, at) = (head[i * 6 + 3] as usize, HEAD * 4 + head[i * 6 + 4] as usize);
            let format = DXGI_FORMAT(head[i * 6 + 2] as i32);
            bench.texture([head[i * 6], head[i * 6 + 1]], (format, flags), state, |x, y| {
                let at = at + y as usize * pitch + x as usize * 4;
                let word = u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
                if i == 0 { word } else { inputs.word(word, i == 1, x, y) }
            })
        };
        let none = D3D12_RESOURCE_FLAG_NONE;
        let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let (picture, a) = texture(0, none, REST);
        let (depth, b) = texture(1, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, copied);
        let (vectors, c) = texture(2, none, copied);
        Some(Kept { picture, depth, vectors, head, _from: [a, b, c] })
    }

    fn render(&self) -> [u32; 2] {
        [self.head[18], self.head[19]]
    }

    fn context(&self, bench: &Bench) -> Context {
        let format = DXGI_FORMAT(self.head[2] as i32);
        Context::make(&bench.device, [self.head[0], self.head[1]], format, self.render()).unwrap()
    }

    fn outputs(&self, bench: &Bench, times: &[f32]) -> Vec<Output> {
        let format = write_format(DXGI_FORMAT(self.head[2] as i32));
        times.iter().map(|&t| bench.output([self.head[0], self.head[1]], format, t)).collect()
    }

    fn frame<'a>(&'a self, outputs: &'a [Output]) -> Frame<'a> {
        let float = |i: usize| f32::from_bits(self.head[i]);
        Frame {
            picture: &self.picture,
            outputs,
            render: self.render(),
            vectors_scale: [float(20), float(21)],
            planes: [float(22), float(23)],
            depth_inverted: self.head[24] != 0,
            reset: self.head[25] != 0,
            apart: self.head[43] != 0,
            camera: (self.head[26] != 0)
                .then(|| std::array::from_fn(|r| std::array::from_fn(|c| float(27 + r * 4 + c)))),
        }
    }
}

const TIMES: [f32; 2] = [1.0 / 3.0, 2.0 / 3.0];

/// `MVFG_KEPT=<folder>;<second>,<second>;<folder for the pictures>`, and
/// `MVFG_SOURCE=<file>` for other rules than the built ones, then
/// `cargo test -p victory-gpu --all-features --lib mvfg::tests::replay -- --ignored --nocapture`:
/// between each two frames kept, the pictures at a third and two thirds, as
/// `<second>-<n>-<33|67>.raw`, 4 bytes a pixel.
#[test]
#[ignore = "needs frames kept in play"]
fn pictures_are_made_again_from_frames_kept() {
    let asked = std::env::var("MVFG_KEPT").expect("MVFG_KEPT");
    let [from, marks, to] = asked.split(';').collect::<Vec<_>>()[..] else { panic!("{asked}") };
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    std::fs::create_dir_all(to).unwrap();
    for mark in marks.split(',') {
        let mut context = None;
        for n in 0.. {
            let Some(kept) = Kept::load(&bench, &format!("{from}/{mark}-{n}.bin")) else { break };
            let context = context.get_or_insert_with(|| kept.context(&bench));
            let outputs = kept.outputs(&bench, if n == 0 { &[] } else { &TIMES });
            context.take(&bench.list, &kept.depth, &kept.vectors).unwrap();
            context.generate(&bench.list, &kept.frame(&outputs)).unwrap();
            bench.run();
            for output in &outputs {
                let size = [kept.head[0], kept.head[1]];
                let bytes: Vec<u8> = bench.read(&output.picture, size).iter().flat_map(|x| x.to_le_bytes()).collect();
                let name = format!("{to}/{mark}-{n}-{}.raw", (output.time * 100.0).round());
                std::fs::write(name, bytes).unwrap();
            }
        }
        eprintln!("{mark} done");
    }
}

/// The same `MVFG_KEPT` (nothing is written) and `MVFG_SOURCE`: the card's time
/// for each pass between each two frames kept, with two pictures made. The
/// frames of a second are run through eight times, the first of them only to
/// wake the card.
#[test]
#[ignore = "needs frames kept in play"]
fn what_each_pass_costs_on_frames_kept() {
    const ROUNDS: usize = 8;
    const MARKS_MOST: u32 = 64;
    let asked = std::env::var("MVFG_KEPT").expect("MVFG_KEPT");
    let [from, marks, _] = asked.split(';').collect::<Vec<_>>()[..] else { panic!("{asked}") };
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let (times, at) = bench.buffer(u64::from(MARKS_MOST) * 8, true);
    // SAFETY: plain creation; the heap is live while the lists run.
    let (heap, second): (ID3D12QueryHeap, u64) = unsafe {
        let mut heap = None;
        let desc = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: MARKS_MOST, NodeMask: 0 };
        bench.device.CreateQueryHeap(&desc, &mut heap).unwrap();
        (heap.unwrap(), bench.queue.GetTimestampFrequency().unwrap())
    };
    let names: [&str; PASSES + 1] = std::array::from_fn(|n| NAMES.get(n).copied().unwrap_or("copies"));
    eprintln!("ms a title frame with two pictures made, median of the rounds, mean of the frames");
    eprintln!("second   {}      all", names.map(|n| format!("{n:>11}")).concat());
    for mark in marks.split(',') {
        let frames: Vec<Kept> = (0..).map_while(|n| Kept::load(&bench, &format!("{from}/{mark}-{n}.bin"))).collect();
        bench.run();
        let Some(first) = frames.first() else { continue };
        let context = first.context(&bench);
        let outputs = first.outputs(&bench, &TIMES);
        // By frame and pass: the rounds' times.
        let mut took = vec![[const { Vec::new() }; PASSES + 1]; frames.len()];
        for round in 0..ROUNDS {
            for (n, kept) in frames.iter().enumerate() {
                MARKS.set(Some((heap.clone(), Vec::new())));
                context.take(&bench.list, &kept.depth, &kept.vectors).unwrap();
                context.generate(&bench.list, &kept.frame(if n == 0 { &[] } else { &outputs })).unwrap();
                let (_, passes) = MARKS.take().unwrap();
                let count = passes.len();
                assert!(count <= MARKS_MOST as usize);
                // SAFETY: an open list and live objects; the buffer is read
                // once the list has run.
                let stamps = unsafe {
                    bench.list.ResolveQueryData(&heap, D3D12_QUERY_TYPE_TIMESTAMP, 0, count as u32, &times, 0);
                    bench.run();
                    std::slice::from_raw_parts(at.cast::<u64>(), count).to_vec()
                };
                if round == 0 || n == 0 {
                    continue;
                }
                let mut sums = [0.0; PASSES + 1];
                for (pass, two) in passes[1..].iter().zip(stamps.windows(2)) {
                    sums[*pass] += (two[1] - two[0]) as f64 * 1000.0 / second as f64;
                }
                for (all, sum) in took[n].iter_mut().zip(sums) {
                    all.push(sum);
                }
            }
        }
        let mean: [f64; PASSES + 1] = std::array::from_fn(|pass| {
            let medians = took[1..].iter().map(|f| {
                let mut all = f[pass].clone();
                all.sort_by(f64::total_cmp);
                all[all.len() / 2]
            });
            medians.sum::<f64>() / (frames.len() - 1).max(1) as f64
        });
        eprintln!("{mark:<9}{} {:>8.2}", mean.map(|m| format!("{m:>11.3}")).concat(), mean.iter().sum::<f64>());
    }
}

/// What a stress run puts in place of a frame's depth and motion vectors.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Inputs {
    /// Nothing: as kept.
    Kept,
    /// Any bits at all: not-a-numbers, infinities, every size.
    Noise,
    /// One depth and vectors that part each two texels by some 40 pixels: the
    /// longest ways the wide cracks take, at every texel.
    Apart,
    /// Not-a-numbers alone.
    None,
}

impl Inputs {
    /// What stands for `word` of the depth (a float) or of the motion
    /// vectors (two half floats, in pixels).
    fn word(self, word: u32, depth: bool, x: u32, y: u32) -> u32 {
        match (self, depth) {
            (Inputs::Kept, _) => word,
            (Inputs::Noise, _) => {
                let n = (x ^ y << 13 ^ u32::from(depth) << 27).wrapping_mul(0x9E37_79B9);
                (n ^ n >> 15).wrapping_mul(0x85EB_CA6B) ^ word
            }
            (Inputs::Apart, true) => 0.01f32.to_bits(),
            // (24 pixels one way and the other.)
            (Inputs::Apart, false) => [0x4E00, 0xCE00][(x & 1) as usize] | [0x4E00, 0xCE00][(y & 1) as usize] << 16,
            (Inputs::None, true) => 0x7FC0_0000,
            (Inputs::None, false) => 0x7E00_7E00,
        }
    }
}

/// `MVFG_STRESS=<seconds>;<kept|noise|apart|none>;<pictures a frame, 0: 1 to 12 in turn>;<lists in flight>`
/// with `MVFG_KEPT` (nothing is written), `VICTORY_MARKS=own` and
/// `VICTORY_MVFG_OFF`: the frames kept, made again without a stop until the
/// time is over or the card is gone (S65: it stopped in the list that makes
/// them), with a second queue that copies pictures, as the window's does. May need the PC started again: only with someone beside it.
#[test]
#[ignore = "meant to stop the card"]
fn frames_kept_are_made_without_a_stop() {
    let asked = std::env::var("MVFG_KEPT").expect("MVFG_KEPT");
    let [from, marks, _] = asked.split(';').collect::<Vec<_>>()[..] else { panic!("{asked}") };
    let how = std::env::var("MVFG_STRESS").expect("MVFG_STRESS");
    let [seconds, inputs, pictures, flying] = how.split(';').collect::<Vec<_>>()[..] else { panic!("{how}") };
    let inputs = match inputs {
        "kept" => Inputs::Kept,
        "noise" => Inputs::Noise,
        "apart" => Inputs::Apart,
        "none" => Inputs::None,
        _ => panic!("{how}"),
    };
    let number = |s: &str| s.parse::<usize>().expect("a number");
    let (seconds, pictures, flying) = (number(seconds) as u64, number(pictures), number(flying));
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let mut frames: Vec<Kept> = Vec::new();
    for mark in marks.split(',') {
        frames.extend((0..).map_while(|n| Kept::load_as(&bench, &format!("{from}/{mark}-{n}.bin"), inputs)));
        bench.run();
    }
    let first = frames.first().expect("frames kept");
    let context = first.context(&bench);
    let times: Vec<f32> = (1..=MOST).map(|n| n as f32 / (MOST + 1) as f32).collect();
    let outputs = first.outputs(&bench, &times);
    let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
    // SAFETY: plain creation; the lists, allocators and pictures live until
    // the end, and none is recorded again before its fence is there.
    unsafe {
        let made = || {
            let allocator: ID3D12CommandAllocator = bench.device.CreateCommandAllocator(kind).unwrap();
            let list: ID3D12GraphicsCommandList = bench.device.CreateCommandList(0, kind, &allocator, None).unwrap();
            list.Close().unwrap();
            (allocator, list)
        };
        let lists: Vec<_> = (0..flying).map(|_| made()).collect();
        let copies: Vec<_> = (0..flying).map(|_| made()).collect();
        let window: ID3D12CommandQueue =
            bench.device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
        let (fence, copied): (ID3D12Fence, ID3D12Fence) = (
            bench.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap(),
            bench.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap(),
        );
        let shown = first.outputs(&bench, &[0.3, 0.6]);
        let [to, of] = [&shown[0].picture, &shown[1].picture];
        let (started, mut said) = (std::time::Instant::now(), std::time::Instant::now());
        let (mut n, mut made, mut longest) = (0u64, 0usize, 0.0f64);
        let gone = loop {
            if let Err(e) = bench.device.GetDeviceRemovedReason() {
                break Some(e);
            }
            if started.elapsed().as_secs() >= seconds {
                break None;
            }
            let at = (n % flying as u64) as usize;
            if n >= flying as u64 {
                // (Returns too when the device is lost.)
                let waited = std::time::Instant::now();
                let _ = fence.SetEventOnCompletion(n + 1 - flying as u64, HANDLE::default());
                let _ = copied.SetEventOnCompletion(n + 1 - flying as u64, HANDLE::default());
                longest = longest.max(waited.elapsed().as_secs_f64() * 1000.0);
                if bench.device.GetDeviceRemovedReason().is_err() {
                    continue;
                }
            }
            let kept = &frames[n as usize % frames.len()];
            let count = if pictures == 0 { n as usize % MOST + 1 } else { pictures.min(MOST) };
            let (allocator, list) = &lists[at];
            allocator.Reset().unwrap();
            list.Reset(allocator, None).unwrap();
            crate::host::marks::ours(list, "a frame, begun", true);
            context.take(list, &kept.depth, &kept.vectors).unwrap();
            context.generate(list, &kept.frame(&outputs[..count])).unwrap();
            crate::host::marks::ours(list, "a frame, done", false);
            list.Close().unwrap();
            bench.queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
            n += 1;
            bench.queue.Signal(&fence, n).unwrap();
            // The window's side: a copy between two pictures of its own.
            let (allocator, list) = &copies[at];
            allocator.Reset().unwrap();
            list.Reset(allocator, None).unwrap();
            let written = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
            let [source, dest] = [D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST];
            list.ResourceBarrier(&[transition(to, written, dest), transition(of, written, source)]);
            list.CopyResource(to, of);
            list.ResourceBarrier(&[transition(to, dest, written), transition(of, source, written)]);
            list.Close().unwrap();
            window.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
            window.Signal(&copied, n).unwrap();
            made += count;
            if said.elapsed().as_secs() >= 15 {
                said = std::time::Instant::now();
                eprintln!("{:>4} s: {n} frames, {made} pictures, longest wait {longest:.1} ms", started.elapsed().as_secs());
            }
        };
        eprintln!(
            "{how}: {n} frames, {made} pictures in {:.0} s, longest wait {longest:.1} ms: {}",
            started.elapsed().as_secs_f64(),
            gone.as_ref().map_or("the card held".to_owned(), |e| format!("THE CARD IS GONE ({e}){}", crate::host::marks::at_loss()))
        );
        assert!(gone.is_none());
    }
}
