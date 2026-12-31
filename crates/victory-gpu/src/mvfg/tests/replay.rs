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
        let file = std::fs::read(path).ok()?;
        let head: Vec<u32> =
            file[..HEAD * 4].chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
        let texture = |i: usize, flags, state| {
            let (pitch, at) = (head[i * 6 + 3] as usize, HEAD * 4 + head[i * 6 + 4] as usize);
            let format = DXGI_FORMAT(head[i * 6 + 2] as i32);
            bench.texture([head[i * 6], head[i * 6 + 1]], (format, flags), state, |x, y| {
                let at = at + y as usize * pitch + x as usize * 4;
                u32::from_le_bytes(file[at..at + 4].try_into().unwrap())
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
    let names: [&str; PASSES + 1] = [
        "clear", "prep", "keys", "scatter", "down", "up", "resolve", "close", "keys before", "before", "behind", "stays",
        "wide keys", "wide", "copies",
    ];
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
