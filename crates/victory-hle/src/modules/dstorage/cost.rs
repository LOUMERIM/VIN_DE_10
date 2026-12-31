//! What unpacking takes, on requests the title made: a measurement, run by name.

use super::*;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryThreadCycleTime(thread: *mut std::ffi::c_void, cycles: *mut u64) -> i32;
}

/// What this thread has run, waits left out, in cycles of the processor's clock.
fn ran() -> u64 {
    let mut cycles = 0;
    // SAFETY: the calling thread's own pseudo handle, with room for the answer.
    unsafe { QueryThreadCycleTime(-2isize as *mut _, &mut cycles) };
    cycles
}

/// `DSTORAGE_KEPT="<a VICTORY_DSTORAGE_LOG file>;<the title's folder>;<from>;<to>"`, seconds from the log's first request:
/// reads those requests' bytes again and unpacks them on this thread.
#[test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
fn what_unpacking_costs_on_requests_kept() {
    let Ok(asked) = std::env::var("DSTORAGE_KEPT") else { return };
    let [log, folder, from, to] = asked.split(';').collect::<Vec<_>>().try_into().expect("log;folder;from;to");
    let [from, to] = [from, to].map(|t| t.parse::<u64>().unwrap() * 1000);
    let (clock, began) = (std::time::Instant::now(), ran());
    while clock.elapsed().as_millis() < 200 {}
    let a_second = (ran() - began) as f64 / clock.elapsed().as_secs_f64();
    let mut files = std::collections::HashMap::new();
    let mut first = None;
    // (What is unpacked goes round in memory that is there already, as the title's is.)
    let (mut room, mut next) = (vec![1u8; 64 << 20], 0);
    // (By size: how many, bytes read and unpacked, seconds the thread ran reading and unpacking, and seconds reading took.)
    let mut sums = std::collections::BTreeMap::<u32, (u64, [u64; 2], [f64; 3])>::new();
    for line in std::fs::read_to_string(log).unwrap().lines() {
        let part: Vec<_> = line.split('\t').collect();
        match part[..] {
            ["F", handle, name] => {
                let path = std::path::Path::new(folder).join(name.trim_start_matches("G:\\"));
                files.insert(handle.to_owned(), std::fs::File::open(&path).ok());
            }
            ["R", _, _, handle, offset, size, out, options, at, ..] => {
                let at: u64 = at.parse().unwrap();
                let since = at.saturating_sub(*first.get_or_insert(at));
                let options = u64::from_str_radix(options, 16).unwrap();
                if !(from..to).contains(&since) || options & ZLIB == 0 || options & BCPACK != 0 {
                    continue;
                }
                let Some(Some(file)) = files.get(handle) else { continue };
                let [offset, size, out] = [offset, size, out].map(|n| n.parse::<u64>().unwrap());
                let mut source = vec![0; size as usize];
                if next + out as usize > room.len() {
                    next = 0;
                }
                let unpacked = &mut room[next..next + out as usize];
                next += out as usize;
                let (clock, start) = (std::time::Instant::now(), ran());
                std::os::windows::fs::FileExt::seek_read(file, &mut source, offset).unwrap();
                let (waited, read) = (clock.elapsed().as_secs_f64(), (ran() - start) as f64 / a_second);
                let start = ran();
                let n = inflate(&source, unpacked).unwrap();
                let took = (ran() - start) as f64 / a_second;
                let sum = sums.entry(out.next_power_of_two().ilog2()).or_default();
                sum.0 += 1;
                sum.1 = [sum.1[0] + size, sum.1[1] + n as u64];
                sum.2 = [sum.2[0] + read, sum.2[1] + took, sum.2[2] + waited];
            }
            _ => {}
        }
    }
    let mut all = (0, 0, 0.0, 0.0, 0.0);
    for (size, (count, [packed, unpacked], [read, took, waited])) in sums {
        eprintln!(
            "up to {:>8}: {count:>6} requests, {:>7.1} MB to {:>7.1}, read {read:.2} s ({waited:.2} by the clock), unpacked {took:.2} s: {:.0} MB/s",
            1u64 << size,
            packed as f64 / 1e6,
            unpacked as f64 / 1e6,
            unpacked as f64 / 1e6 / took
        );
        all = (all.0 + count, all.1 + unpacked, all.2 + read, all.3 + took, all.4 + waited);
    }
    eprintln!("{} requests, {:.0} MB, read {:.2} s ({:.2} by the clock), unpacked {:.2} s: {:.0} MB/s", all.0, all.1 as f64 / 1e6, all.2, all.4, all.3, all.1 as f64 / 1e6 / all.3);
}

/// How long the disk takes for those reads with nothing else going on, past Windows's cache, from one thread to many.
#[test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
fn what_the_disk_takes_on_requests_kept() {
    use std::os::windows::fs::{FileExt, OpenOptionsExt};
    const NO_BUFFERING: u32 = 0x2000_0000;
    let Ok(asked) = std::env::var("DSTORAGE_KEPT") else { return };
    let [log, folder, from, to] = asked.split(';').collect::<Vec<_>>().try_into().expect("log;folder;from;to");
    let [from, to] = [from, to].map(|t| t.parse::<u64>().unwrap() * 1000);
    let mut files = std::collections::HashMap::new();
    let (mut first, mut reads) = (None, Vec::new());
    for line in std::fs::read_to_string(log).unwrap().lines() {
        let part: Vec<_> = line.split('\t').collect();
        match part[..] {
            ["F", handle, name] => {
                let path = std::path::Path::new(folder).join(name.trim_start_matches("G:\\"));
                let file = std::fs::OpenOptions::new().read(true).custom_flags(NO_BUFFERING).open(&path);
                files.insert(handle.to_owned(), file.ok());
            }
            ["R", _, _, handle, offset, size, _, _, at, ..] => {
                let at: u64 = at.parse().unwrap();
                if (from..to).contains(&at.saturating_sub(*first.get_or_insert(at))) && matches!(files.get(handle), Some(Some(_))) {
                    let [offset, size] = [offset, size].map(|n| n.parse::<u64>().unwrap());
                    let start = offset & !4095;
                    reads.push((handle.to_owned(), start, ((offset + size).next_multiple_of(4096) - start) as usize));
                }
            }
            _ => {}
        }
    }
    // (Each kind four times, on parts that lie apart: what the reads are like changes along the way.)
    let kinds = [(12, false), (12, true), (4, false), (4, true)];
    for (part, (threads, joined)) in reads.chunks(reads.len() / 16).zip(kinds.into_iter().cycle()) {
        // Neighbours among 128 asked for one after the other, over the padding between them.
        let whole: Vec<_> = part
            .chunks(128)
            .flat_map(|few| {
                let mut few = few.to_vec();
                few.sort();
                let mut out: Vec<(String, u64, usize)> = Vec::new();
                for (handle, offset, size) in few {
                    match out.last_mut() {
                        Some(last) if joined && last.0 == handle && offset <= last.1 + last.2 as u64 && last.2 + size <= 1 << 20 => {
                            last.2 = last.2.max((offset - last.1) as usize + size);
                        }
                        _ => out.push((handle, offset, size)),
                    }
                }
                out
            })
            .collect();
        let (asked, part) = (part, &whole);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let start = std::time::Instant::now();
        let mut took: Vec<f64> = std::thread::scope(|s| {
            let work = || {
                let (mut room, mut took) = (vec![0u8; (32 << 20) + 4096], Vec::new());
                let skip = room.as_ptr().align_offset(4096);
                while let Some((handle, offset, size)) = part.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let start = std::time::Instant::now();
                    files[handle].as_ref().unwrap().seek_read(&mut room[skip..][..*size], *offset).unwrap();
                    took.push(start.elapsed().as_secs_f64() * 1e3);
                }
                took
            };
            let all: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
            all.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let seconds = start.elapsed().as_secs_f64();
        took.sort_by(f64::total_cmp);
        let at = |p: usize| took[(took.len() - 1) * p / 100];
        let bytes: usize = asked.iter().map(|r| r.2).sum();
        eprintln!(
            "{threads:>2} threads, joined {joined}: {} requests, {} reads, {:.0} MB in {seconds:.2} s: {:.0} requests and {:.0} MB a second; ms each: half {:.2}, 90 % {:.2}, 99 % {:.2}, all {:.1}",
            asked.len(), part.len(), bytes as f64 / 1e6, asked.len() as f64 / seconds, bytes as f64 / 1e6 / seconds, at(50), at(90), at(99), at(100)
        );
    }
}

/// The title's requests again, each at its time and in its queue, through the scheduler as the switches of this process have
/// it. `VICTORY_DSTORAGE_LOG` says what became of each. `DSTORAGE_LOAD="<threads>;<level>;<busy µs>;<idle µs>"` keeps the
/// processors busy meanwhile, as the title does.
#[test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
fn requests_kept_are_played_again() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
    let Ok(asked) = std::env::var("DSTORAGE_KEPT") else { return };
    let [log, folder, from, to] = asked.split(';').collect::<Vec<_>>().try_into().expect("log;folder;from;to");
    let [from, to] = [from, to].map(|t| t.parse::<u64>().unwrap() * 1000);
    let mut files = std::collections::HashMap::new();
    let (mut first, mut reads) = (None, Vec::new());
    for line in std::fs::read_to_string(log).unwrap().lines() {
        let part: Vec<_> = line.split('\t').collect();
        match part[..] {
            ["F", handle, name] => {
                let path = std::path::Path::new(folder).join(name.trim_start_matches("G:\\"));
                if path.exists() {
                    files.insert(handle.to_owned(), tests::open(&path) as usize);
                }
            }
            ["R", lane, seq, handle, offset, size, out, options, at, submitted, ..] => {
                let at: u64 = at.parse().unwrap();
                let since = at.saturating_sub(*first.get_or_insert(at));
                let options = u64::from_str_radix(options, 16).unwrap() & !PAGE_DESTINATION;
                if let (true, 0, Some(&file)) = ((from..to).contains(&since), options & BCPACK, files.get(handle)) {
                    let [lane, seq, offset, size, out, submitted] =
                        [lane, seq, offset, size, out, submitted].map(|n| n.parse::<u64>().unwrap());
                    reads.push((seq, lane, submitted, (file, offset, size, out, options)));
                }
            }
            _ => {}
        }
    }
    reads.sort();
    // (Written over and over; what a request unpacks to is checked by the sum its own stream carries.)
    const ROOM: usize = 1 << 30;
    let room = vec![0u8; ROOM].leak().as_mut_ptr() as usize;
    if let Ok(load) = std::env::var("DSTORAGE_LOAD") {
        let [threads, level, busy, idle] = load.split(';').map(|n| n.parse::<i32>().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        for _ in 0..threads {
            std::thread::spawn(move || {
                // SAFETY: the pseudo handle of the calling thread.
                unsafe { SetThreadPriority(GetCurrentThread(), level) };
                loop {
                    let start = std::time::Instant::now();
                    while start.elapsed().as_micros() < busy as u128 {
                        std::hint::black_box((0..200u64).fold(1, |a, b| a ^ b.wrapping_mul(a)));
                    }
                    std::thread::sleep(std::time::Duration::from_micros(idle as u64));
                }
            });
        }
    }
    let scheduler = scheduler().unwrap();
    for lane in reads.iter().map(|r| r.1).collect::<std::collections::BTreeSet<_>>() {
        let mut new = Lane::new(0, u16::MAX);
        new.ring = lane < turns::RING_QUEUES;
        scheduler.lock().lanes.insert(lane, new);
    }
    let (start, began) = (std::time::Instant::now(), reads[0].2);
    let mut at = 0;
    for batch in reads.chunk_by(|a, b| (a.1, a.2) == (b.1, b.2)) {
        let due = std::time::Duration::from_millis(batch[0].2.saturating_sub(began));
        std::thread::sleep(due.saturating_sub(start.elapsed()));
        let mut lanes = scheduler.lock();
        let lane = lanes.lanes.get_mut(&batch[0].1).unwrap();
        for &(_, _, _, (file, offset, size, out, options)) in batch {
            if at + out as usize > ROOM {
                at = 0;
            }
            let to = (room + at) as *mut c_void;
            at += (out as usize).next_multiple_of(64);
            let request = tests::request(options, to, out as usize, file as *const c_void, offset, size as usize);
            let note = Note { enqueued: Some(std::time::Instant::now()), ..Default::default() };
            lane.unsubmitted.push(Command::Read(Read { request, note }));
        }
        scheduler.submit(&mut lanes, batch[0].1, false);
    }
    let sent = start.elapsed();
    while scheduler.lock().lanes.values().any(|l| !l.reads.is_empty() || !l.running.is_empty()) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let failed: usize = scheduler.lock().lanes.values().map(|l| l.failures.len()).sum();
    eprintln!("{} requests, sent in {:.2} s, done in {:.2} s, {failed} failed", reads.len(), sent.as_secs_f64(), start.elapsed().as_secs_f64());
    // (The log is written out once a second.)
    std::thread::sleep(std::time::Duration::from_millis(1500));
}
