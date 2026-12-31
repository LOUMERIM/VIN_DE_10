use super::*;

#[test]
fn a_rate_is_a_number_a_screen_can_show() {
    assert_eq!(parse("30"), Some(30));
    assert_eq!(parse(" 60 "), Some(60));
    assert_eq!(parse("0"), None);
    assert_eq!(parse("1"), None);
    assert_eq!(parse("on"), None);
}

#[test]
fn the_upscaling_pass_is_known_by_its_name() {
    assert!(upscales(b"..CS_TAA2_Resolve_a911b49c_Wrapped.."));
    assert!(!upscales(b"..CS_TAA2_UnpackEntityMask_a911b49c.."));
}

#[test]
fn a_frame_uses_one_copy_of_its_inputs_even_if_the_next_one_is_recorded() {
    let mut used = 0;
    // The next frame's copy is there already at the second present, and not
    // yet at the fourth: every frame has one all the same.
    let there = [1, 3, 4, 4, 5];
    assert!(there.iter().all(|&taken| next_copy(&mut used, taken)));
    // A film: no copies any more.
    assert!(!next_copy(&mut used, 5));
    // Copies whose frame was never shown do not pile up.
    assert!(next_copy(&mut used, 50));
    assert!(next_copy(&mut used, 50));
    assert!(!next_copy(&mut used, 50));
}

/// `cargo test -p victory-gpu --lib steady -- --ignored --nocapture`: opens a
/// window for half a minute. Frames unevenly far apart, about 20 a second and
/// then 12, each of five lists that keep the card busy most of the time, go the
/// way the title's do; the pictures must come out at 30.
#[test]
#[ignore = "a measurement on the card, with a window"]
fn uneven_frames_come_out_even() {
    const SECONDS: u64 = 12;
    /// A round's frames: the card's work and the least and most time apart, ms.
    const ROUNDS: [(f64, u32, u32); 2] = [(38.0, 35, 65), (70.0, 55, 110)];
    let host = host().expect("a device");
    let size = (1920, 1080);
    let common = D3D12_RESOURCE_STATE_COMMON;
    let picture = |flags| host.picture(size, flags, common).expect("a picture");
    let none = D3D12_RESOURCE_FLAG_NONE;
    let (shown, a, b) = (picture(D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET), picture(none), picture(none));
    let small = |format| {
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC { Format: format, ..picture_desc((768, 432), none) };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a texture.
        unsafe {
            let flags = D3D12_HEAP_FLAG_NONE;
            host.device.CreateCommittedResource(&heap, flags, &desc, common, None, &mut made).expect("a texture");
        }
        made.expect("a texture")
    };
    let (depth, vectors) = (small(DXGI_FORMAT_R32_FLOAT), small(DXGI_FORMAT_R16G16_FLOAT));
    // Five lists of a frame, so many copies in each.
    let lists: Vec<Vec<HostList>> = (0..4).map(|_| (0..5).map(|_| host.new_list().expect("a list")).collect()).collect();
    lists.iter().flatten().for_each(HostList::close);
    let frame = |lists: &[HostList], copies: usize| {
        let mut last = 0;
        for (i, list) in lists.iter().enumerate() {
            list.reset();
            // SAFETY: an open list and live textures, moved to the states named.
            unsafe {
                let (from, to) = (D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST);
                list.list.ResourceBarrier(&[transition(&a, common, from), transition(&b, common, to)]);
                (0..copies).for_each(|_| list.list.CopyResource(&b, &a));
                list.list.ResourceBarrier(&[transition(&a, from, common), transition(&b, to, common)]);
                if i == 2 && let Some(context) = context(Some([768, 432])) {
                    let inputs = [&depth, &vectors];
                    list.list.ResourceBarrier(&inputs.map(|r| transition(r, common, from)));
                    context.take(&list.list, &depth, &vectors).expect("copies of the inputs");
                    list.list.ResourceBarrier(&inputs.map(|r| transition(r, from, common)));
                    TAKEN.fetch_add(1, Ordering::Release);
                }
            }
            list.close();
            last = host.execute_own(list);
        }
        last
    };
    let ran = |number: u64| {
        while FINISHED.load(Ordering::Acquire) < number {
            std::thread::sleep(Duration::from_micros(200));
        }
    };
    // How many copies keep the card busy for a millisecond.
    ran(frame(&lists[0], 20));
    let started = Instant::now();
    ran(frame(&lists[0], 40));
    let of_one_ms = 40.0 / (started.elapsed().as_secs_f64() * 1000.0);
    let (mut frames, mut random, mut flown) = (0usize, 7u32, [0u64; 4]);
    for (busy, least, most) in ROUNDS {
        let copies = (busy * of_one_ms).clamp(1.0, 2000.0) as usize;
        let (started, before) = (Instant::now(), frames);
        let mut next = started;
        while started.elapsed().as_secs() < SECONDS {
            let at = frames % 4;
            ran(flown[at]);
            flown[at] = frame(&lists[at], copies);
            host.present_steady(30, (&shown, common.0 as u32), None).expect("the frame is shown");
            frames += 1;
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            next += Duration::from_micros(u64::from(least * 1000 + (random >> 16) * (most - least) * 1000 / 65_536));
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
        }
        let rate = (frames - before) as f64 / started.elapsed().as_secs_f64();
        let pictures = std::mem::take(&mut *PRESENTED.lock().unwrap_or_else(|e| e.into_inner()));
        came_out(rate, busy, &pictures);
    }
}

/// Says how `pictures`, from `rate` frames a second, were shown.
fn came_out(rate: f64, busy: f64, pictures: &[Presented]) {
    // (The first two seconds: the window and the passes are being made, or the
    // way behind the title grows for a round's longer frames.)
    let from = pictures.first().expect("pictures").at + 2_000_000_000;
    let steady: Vec<&Presented> = pictures.iter().filter(|p| p.at >= from).collect();
    let mut gaps: Vec<f64> = steady.windows(2).map(|w| (w[1].at - w[0].at) as f64 / 1e6).collect();
    gaps.sort_by(f64::total_cmp);
    let generated = steady.iter().filter(|p| p.generated).count();
    let of = |part: f64| gaps[((gaps.len() - 1) as f64 * part) as usize];
    println!(
        "{rate:.2} frames a second in (the card busy {busy} ms each), {:.2} pictures out, {generated} of {} generated; \
         apart {:.1} ms in the median, 1 in 100 under {:.1} or over {:.1}, from {:.1} to {:.1}",
        1000.0 * gaps.len() as f64 / gaps.iter().sum::<f64>(),
        steady.len(),
        of(0.5),
        of(0.01),
        of(0.99),
        of(0.0),
        of(1.0),
    );
    assert!(generated > 0, "nothing was generated");
    assert!(steady.windows(2).all(|w| w[1].content > w[0].content), "the pictures went back in time");
}

#[test]
fn six_pictures_fill_a_gap_unless_asked() {
    assert_eq!(parse_fill(None), 6);
    assert_eq!(parse_fill(Some("")), 6);
    assert_eq!(parse_fill(Some(" 12 ")), 12);
    assert_eq!(parse_fill(Some("13")), 6);
    assert_eq!(parse_fill(Some("0")), 6);
    assert_eq!((pictures(6), pictures(12)), (12, 15));
}

#[test]
fn long_frames_and_standing_pictures_are_counted() {
    let mut counts = Counts::default();
    [50, 200, 201, 250, 251, 300, 400, 401, 1700].iter().for_each(|ms| counts.frame(ms * 1_000_000));
    assert_eq!(counts.long, [2, 2, 1, 2]);
    [33_000, 100_000, 150_000, 300_000].iter().for_each(|&us| counts.stands(us));
    assert_eq!((counts.stood, counts.stood_us, counts.stood_most_us), (2, 450_000, 300_000));
}

#[test]
fn the_window_has_a_queue_of_normal_priority_unless_asked() {
    assert_eq!(window_queue(None), Window::Normal);
    assert_eq!(window_queue(Some("")), Window::Normal);
    assert_eq!(window_queue(Some("high")), Window::High);
    assert_eq!(window_queue(Some(" title ")), Window::Title);
}
