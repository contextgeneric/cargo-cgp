//! The shape the after-expansion passes share over the buffered diagnostics.

use cargo_cgp_buffer::BufEntry;

use crate::{contain, with_registered_buffer};

/// Run one pass over the buffer of the registered output. The pass collects its candidates under
/// the output's lock, and runs `detect` on them with the lock released, since a query that `detect`
/// runs can emit a diagnostic that takes the same lock. It then takes the lock again, and runs
/// `apply` with what `detect` found.
///
/// Postcondition: `apply` runs only when `collect` still finds the same candidates, so an edit
/// never reaches the wrong entry. The pass edits nothing when no output is registered, when there
/// is no candidate, or when `detect` panics, and it contains the panic.
pub fn buffer_pass<C: PartialEq, D>(
    collect: impl Fn(&[BufEntry]) -> Vec<C>,
    detect: impl FnOnce(&[C]) -> D,
    apply: impl FnOnce(&mut Vec<BufEntry>, &[C], D),
) {
    let Some(candidates) = with_registered_buffer(|buffer| collect(buffer)) else {
        return;
    };
    if candidates.is_empty() {
        return;
    }
    let Ok(detected) = contain(|| detect(&candidates)) else {
        return;
    };
    with_registered_buffer(|buffer| {
        if collect(buffer) == candidates {
            apply(buffer, &candidates, detected);
        }
    });
}
