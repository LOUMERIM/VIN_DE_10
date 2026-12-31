//! One stretch of a list run many times from the very same memory, looking
//! at a few resources only: every run that leaves other bytes than the first
//! is told with what it left, so a difference that comes once in a hundred
//! runs is seen the one time it comes ([`Player::diverge`] has to see it
//! again to halve the list). What the first run left and what the last other
//! run left lie in the capture's folder `again`, as `<resource>-0.bin` and
//! `<resource>-1.bin`.

use super::*;

impl Player {
    /// Runs commands `commands` of the one list in `s.lists` `s.runs` times
    /// and says where `of` came out other than in the first run.
    pub fn again(&mut self, s: &Search, commands: Option<(u32, u32)>, of: &[u32], say: &mut dyn FnMut(String)) -> Result<()> {
        let mut report = Report::default();
        let submits = self.edited(&s.options, &mut report, &[]);
        let flat: Vec<(usize, usize, &Vec<Cmd>)> =
            submits.iter().enumerate().flat_map(|(i, lists)| lists.iter().enumerate().map(move |(j, c)| (i, j, c))).collect();
        let wanted = s.lists.map(|l| l.0 as usize).context("--diverge-in needs one list in --lists")?;
        self.restore(true)?;
        self.fresh = false;
        let mut states = self.start_states();
        for (here, &(i, j, cmds)) in flat.iter().enumerate().take(wanted) {
            let unit = Unit { submit: i, cmds, from: 0, to: cmds.len(), delta: j == 0 };
            self.go(&unit, s.wait_all)?;
            self.commit(&unit, &mut states)?;
            if flat.get(here + 1).is_none_or(|n| n.0 != i) {
                states.decay();
            }
            self.at = states.clone();
        }
        let &(i, j, cmds) = flat.get(wanted).context("no such list")?;
        let (from, to) = commands.map_or((0, cmds.len()), |(a, b)| (a as usize, (b as usize + 1).min(cmds.len())));
        if from > 0 {
            let unit = Unit { submit: i, cmds, from: 0, to: from, delta: j == 0 };
            self.go(&unit, s.wait_all)?;
            self.commit(&unit, &mut states)?;
        }
        let unit = Unit { submit: i, cmds, from, to, delta: j == 0 && from == 0 };
        let reader = self.reader(of)?;
        let after = self.after(&unit, &states);
        let mut first: Option<(Vec<Vec<u64>>, Vec<Vec<u8>>)> = None;
        let mut others = 0;
        let folder = self.folder.join("again");
        for run in 0..s.runs {
            if run > 0 {
                self.put_back_from(&after, &states)?;
            }
            self.go(&unit, s.wait_all)?;
            let now = self.hashes_now(&reader, &after)?;
            let Some((hashes, bytes)) = &first else {
                let bytes: Vec<Vec<u8>> = reader.parts.iter().map(|p| reader.bytes(p).to_vec()).collect();
                let _ = std::fs::create_dir_all(&folder);
                for (part, bytes) in reader.parts.iter().zip(&bytes) {
                    std::fs::write(folder.join(format!("{}-0.bin", part.id)), bytes)?;
                }
                first = Some((now, bytes));
                continue;
            };
            if *hashes == now {
                continue;
            }
            others += 1;
            for (part, was) in reader.parts.iter().zip(bytes) {
                if let Some(line) = apart(was, reader.bytes(part)) {
                    say(format!("run {run}: {}: {line}", self.called(part.id)));
                    if run + 1 == s.runs {
                        std::fs::write(folder.join(format!("{}-1.bin", part.id)), reader.bytes(part))?;
                    }
                }
            }
        }
        say(format!("commands {from}..{to} of list {wanted}: {others} of {} runs left other bytes than the first", s.runs - 1));
        self.at = after;
        self.restore_all()
    }
}

/// Where two contents part, in words; none if they are the same.
fn apart(a: &[u8], b: &[u8]) -> Option<String> {
    let word = |v: &[u8], i: usize| u32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap_or_default());
    let differ: Vec<usize> = (0..a.len().min(b.len()) / 4).filter(|&i| word(a, i) != word(b, i)).collect();
    let (&start, &end) = (differ.first()?, differ.last()?);
    // Stretches with no more than 64 bytes between what differs.
    let mut runs: Vec<(usize, usize, usize)> = Vec::new();
    for &i in &differ {
        match runs.last_mut() {
            Some(run) if i - run.1 <= 16 => (run.1, run.2) = (i, run.2 + 1),
            _ => runs.push((i, i, 1)),
        }
    }
    let far = |i: &usize| (f32::from_bits(word(a, *i)) - f32::from_bits(word(b, *i))).abs();
    let most = differ.iter().map(far).filter(|d| d.is_finite() && *d < 1e6).fold(0.0, f32::max);
    let places: Vec<String> = runs.iter().take(12).map(|r| format!("{:#x}..{:#x} ({})", r.0 * 4, r.1 * 4 + 4, r.2)).collect();
    let sample: Vec<String> = differ
        .iter()
        .take(10)
        .map(|&i| {
            let (x, y) = (word(a, i), word(b, i));
            format!("+{:#x}: {x:08x} {y:08x} ({} {})", i * 4, f32::from_bits(x), f32::from_bits(y))
        })
        .collect();
    Some(format!(
        "{} dwords in {:#x}..{:#x}, {} stretches [{}], read as numbers up to {most} apart: {}",
        differ.len(),
        start * 4,
        end * 4 + 4,
        runs.len(),
        places.join(", "),
        sample.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_parts_is_told_by_stretches() {
        let a = vec![0u8; 400];
        let mut b = a.clone();
        assert_eq!(super::apart(&a, &b), None);
        b[8..12].copy_from_slice(&1.5f32.to_le_bytes());
        b[12..16].copy_from_slice(&2f32.to_le_bytes());
        b[300..304].copy_from_slice(&1f32.to_le_bytes());
        let told = super::apart(&a, &b).unwrap();
        assert!(told.starts_with("3 dwords in 0x8..0x130, 2 stretches [0x8..0x10 (2), 0x12c..0x130 (1)], read as numbers up to 2 apart"), "{told}");
    }
}
