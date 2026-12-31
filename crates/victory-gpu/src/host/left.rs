//! The host copies in which a list's shaders write what stays on the card (write-combined title memory,
//! `VICTORY_WC_NO_BACK`): nothing else of such a write is kept, and what goes up into the copy later has to know which
//! submission it was in (`crate::watch::reused`).

use super::*;

impl HostList {
    /// Shaders of the list write in `shadow` what is not copied back.
    pub(crate) fn defer_left(&self, shadow: &std::sync::Arc<crate::shadow::Shadow>) {
        let left = &mut self.deferred().left;
        // (A few copies, the same ones dispatch after dispatch.)
        if !left.iter().rev().any(|had| std::sync::Arc::ptr_eq(had, shadow)) {
            left.push(shadow.clone());
        }
    }
}

/// The lists of `runs` go to the card as submission `number`, and what goes up ahead of them is not taken yet.
pub(super) fn sent(runs: &[&HostList], number: u64) {
    for list in runs {
        for shadow in &list.deferred().left {
            shadow.shaders_wrote(number);
        }
    }
}
