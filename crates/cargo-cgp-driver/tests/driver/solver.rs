//! Tests for what the tool takes from the defaults of the pinned compiler.

use rustc_session::config::{NextSolverConfig, Options};

// Property: without a flag, the pinned compiler checks every goal with the next-generation trait
//   solver. The walk asks its questions of that solver, and the UI snapshots hold its answers. The
//   driver passes no flag for it, so a nightly with another default has to fail here at the bump.
#[test]
fn the_pinned_compiler_uses_the_next_solver_by_default() {
    let options = Options::default();
    assert_eq!(
        options.unstable_opts.next_solver,
        NextSolverConfig::Globally
    );
}
