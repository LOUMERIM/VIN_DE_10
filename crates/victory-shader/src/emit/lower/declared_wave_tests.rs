use super::{declared_wave, padded_threads};

/// Groups of several whole console waves, up to the host's 1,024
/// threads, are padded; one wave, part of one, or more are not.
#[test]
fn padded_groups_are_whole_console_waves_past_one() {
    assert_eq!(padded_threads(64), Some(128), "two console waves, two host waves");
    assert_eq!(padded_threads(256), Some(512));
    assert_eq!(padded_threads(512), Some(1024), "the host's most");
    assert_eq!(padded_threads(544), None, "past 1,024 host threads");
    assert_eq!(padded_threads(32), None, "one wave: declared_wave");
    assert_eq!(padded_threads(48), None, "a console wave not whole");
    assert_eq!(padded_threads(8), None);
}

/// Only a wave32 group that is one whole wave, on a host of wider waves
/// alone, declares the host's width; nothing changes elsewhere.
#[test]
fn a_whole_wave_group_takes_the_hosts_narrowest_wave() {
    assert_eq!(declared_wave(32, true, 64), 64, "RX 580: a group of 32 threads");
    assert_eq!(declared_wave(32, false, 64), 32, "more or fewer threads than a console wave");
    assert_eq!(declared_wave(32, true, 32), 32, "RDNA and NVIDIA run waves of 32");
    assert_eq!(declared_wave(32, true, 0), 32, "host not known");
    assert_eq!(declared_wave(64, true, 64), 64);
    assert_eq!(declared_wave(64, false, 32), 64, "the host of 32 has its own forms");
}
