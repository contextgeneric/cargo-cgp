//! The rustc phrasing that makes a diagnostic an orphan-rule candidate.

use cargo_cgp_wiring_conflicts::mentions_orphan_param_text;

// Property: `mentions_orphan_param_text` holds only for the orphan phrasing naming a reserved
//   machinery parameter, neither alone (its doc).
#[test]
fn orphan_signal_needs_both_the_phrase_and_a_reserved_marker() {
    // The CGP macros emit `__Components__`/`__Table__`, so the reserved marker beside the coherence
    // phrasing identifies a namespace-orphan candidate.
    assert!(mentions_orphan_param_text(
        "type parameter `__Components__` must be used as an argument to some local type"
    ));
    // A genuine non-CGP orphan error carries the phrase but no reserved marker: not a candidate.
    assert!(!mentions_orphan_param_text(
        "type parameter `T` must be used as an argument to some local type"
    ));
    // The reserved marker alone, in an unrelated message, is not the orphan shape either.
    assert!(!mentions_orphan_param_text(
        "cannot find type `__Table__` in this scope"
    ));
}
