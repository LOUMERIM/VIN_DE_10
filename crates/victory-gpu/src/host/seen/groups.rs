//! Diagnostics (`VICTORY_SEEN_GROUPS=<frame>,<file>`: from that frame on, into
//! that file; off by default): how many groups each held mesh call ran
//! (`crate::draw`'s `MeshRun`). An indirect call's are known to the card alone,
//! where the title's culling passes wrote them: each is copied out of the
//! commands made of its record, and read some frames later. An object that
//! loses a piece for one frame ran fewer groups in it (what wrote the count
//! went wrong) or as many (what its groups read did).
//!
//! 32 bytes a call, little endian: the title's frame, the list (its address),
//! the call's number among the held ones, the program's (told in the log with
//! its name, `seen-groups`), its record's address in title memory (8 bytes; 0:
//! a direct call), the groups (all ones: the list never ran) and the depth
//! target (its address).

use std::io::Write;

use super::*;

/// Dwords read back, taken in turn: some 300 frames of calls.
const SLOTS: usize = 1 << 20;
/// Frames after which a frame's lists have surely run.
const AFTER: u64 = 40;

fn asked() -> Option<&'static (u64, String)> {
    static ASKED: OnceLock<Option<(u64, String)>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let text = std::env::var("VICTORY_SEEN_GROUPS").ok()?;
            let (from, file) = text.split_once(',')?;
            Some((from.trim().parse().ok()?, file.trim().to_string()))
        })
        .as_ref()
}

pub(crate) fn on() -> bool {
    asked().is_some_and(|a| crate::queue::presented() >= a.0) && ring().is_some()
}

/// The memory read back, and where it is mapped.
fn ring() -> Option<&'static (ID3D12Resource, usize)> {
    static RING: OnceLock<Option<(ID3D12Resource, usize)>> = OnceLock::new();
    RING.get_or_init(|| {
        let (buffer, data) = host()?.shared_buffer(4 * SLOTS as u64)?;
        Some((buffer, data as usize))
    })
    .as_ref()
}

/// One held call.
struct Call {
    frame: u64,
    list: u32,
    call: u32,
    program: u32,
    record: u64,
    /// Its groups, or the dword of [`ring`] they come in.
    groups: Result<u32, usize>,
    depth: u32,
}

#[derive(Default)]
struct Calls {
    waiting: VecDeque<Call>,
    programs: HashMap<usize, u32>,
    next: usize,
    file: Option<std::io::BufWriter<std::fs::File>>,
    written: u64,
}

static CALLS: Mutex<Option<Calls>> = Mutex::new(None);

/// A held call of a run: its number, its pipeline and that one's name, and its
/// record's address in title memory and where its groups stand in the run's
/// commands, or a direct call's groups.
pub(crate) type Held<'a> = (u32, usize, &'a str, Result<u32, (u64, u64)>);

/// Notes a run's calls; `list` copies the groups out of `commands`, which can
/// be copied from.
pub(crate) fn note(list: &ID3D12GraphicsCommandList, commands: Option<&ID3D12Resource>, depth: usize, held: &[Held]) {
    let Some((to, data)) = ring() else { return };
    let frame = crate::frame::current();
    let mut calls = CALLS.lock().unwrap_or_else(|e| e.into_inner());
    let calls = calls.get_or_insert_default();
    for &(call, pipeline, name, groups) in held {
        let known = calls.programs.len() as u32;
        let program = *calls.programs.entry(pipeline).or_insert_with(|| {
            tracing::info!("seen-groups program {known} is {name}");
            known
        });
        let (record, groups) = match (groups, commands) {
            (Ok(groups), _) => (0, Ok(groups)),
            (Err(_), None) => continue,
            (Err((record, at)), Some(commands)) => {
                let slot = calls.next % SLOTS;
                calls.next += 1;
                // SAFETY: a dword of the mapping; the list is open, both
                // buffers live as long as the program (ours) or are held by
                // the list (the commands).
                unsafe {
                    ((data + 4 * slot) as *mut u32).write_volatile(u32::MAX);
                    list.CopyBufferRegion(to, 4 * slot as u64, commands, at, 4);
                }
                (record, Err(slot))
            }
        };
        calls.waiting.push_back(Call {
            frame,
            list: (std::ptr::from_ref(list) as usize >> 4) as u32,
            call,
            program,
            record,
            groups,
            depth: (depth >> 4) as u32,
        });
    }
}

/// Writes down the calls of the frames that are surely over.
pub(crate) fn tell() {
    let Some((_, path)) = asked() else { return };
    let mut calls = CALLS.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(calls), Some((_, data))) = (calls.as_mut(), ring()) else { return };
    let over = crate::frame::current();
    let mut out = Vec::new();
    while calls.waiting.front().is_some_and(|c| c.frame + AFTER <= over) {
        let Some(c) = calls.waiting.pop_front() else { break };
        // SAFETY: a dword of the mapping.
        let groups = c.groups.unwrap_or_else(|slot| unsafe { ((data + 4 * slot) as *const u32).read_volatile() });
        for word in [c.frame as u32, c.list, c.call, c.program, c.record as u32, (c.record >> 32) as u32, groups, c.depth] {
            out.extend_from_slice(&word.to_le_bytes());
        }
    }
    if out.is_empty() {
        return;
    }
    if calls.file.is_none() {
        match std::fs::File::create(path) {
            Ok(file) => calls.file = Some(std::io::BufWriter::with_capacity(1 << 20, file)),
            Err(error) => {
                if calls.written == 0 {
                    tracing::warn!(%error, "seen-groups: no file to write to");
                }
                calls.written += 1;
                return;
            }
        }
    }
    if let Some(file) = calls.file.as_mut() {
        let _ = file.write_all(&out);
        // (A run is closed from outside: what is in the buffer would be lost.)
        let _ = file.flush();
    }
    calls.written += out.len() as u64 / 32;
}
