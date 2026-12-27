//! Which warnings are left out as ones that a question of the tool caused.

use std::thread;

use cargo_cgp_emitter::{TransformingHere, contain, is_from_own_question};
use rustc_errors::emitter::SilentEmitter;
use rustc_errors::{DiagCtxt, DiagInner};
use rustc_lint_defs::Lint;
use rustc_lint_defs::builtin::{DEAD_CODE, RECURSION_DEPTH_EXCEEDING_LIMIT};

/// A warning of `lint`, as rustc builds one.
fn warning_of(lint: &Lint) -> DiagInner {
    let dcx = DiagCtxt::new(Box::new(SilentEmitter));
    let mut diag = dcx.handle().struct_warn("a warning");
    diag.is_lint(lint.name_lower(), true, None);
    let built = DiagInner::clone(&diag);
    diag.cancel();
    built
}

/// A warning that is no lint's.
fn plain_warning() -> DiagInner {
    let mut diag = warning_of(DEAD_CODE);
    diag.is_lint = None;
    diag
}

// Concern: rustc gives the lint for some programs itself, and another thread can emit it while this
//   one transforms.
// Handled: the lint is left out only on the thread that transforms.
// Property: a diagnostic is left out exactly when it is the lint on the recursion limit and its
//   thread is marked.
#[test]
fn only_the_recursion_lint_of_a_marked_thread_is_left_out() {
    let lint = warning_of(RECURSION_DEPTH_EXCEEDING_LIMIT);
    let others = [warning_of(DEAD_CODE), plain_warning()];
    assert!(!is_from_own_question(&lint));
    let _transforming = TransformingHere::mark();
    assert!(is_from_own_question(&lint));
    for other in &others {
        assert!(!is_from_own_question(other), "{:?}", other.is_lint);
    }
    let elsewhere = thread::scope(|scope| scope.spawn(|| is_from_own_question(&lint)).join());
    assert!(!elsewhere.expect("the thread ends"));
}

// Concern: a transform can unwind and be contained, and a mark that stayed would hide a warning of
//   the program.
// Handled: the mark goes with its value.
// Property: a thread is marked as long as one of its values lives, also when one inside another
//   goes first, and no longer than that, also after a panic.
#[test]
fn the_mark_goes_with_its_value() {
    let lint = warning_of(RECURSION_DEPTH_EXCEEDING_LIMIT);
    let outer = TransformingHere::mark();
    drop(TransformingHere::mark());
    assert!(is_from_own_question(&lint), "the outer one still lives");
    drop(outer);
    assert!(!is_from_own_question(&lint));
    let contained = contain(|| {
        let _transforming = TransformingHere::mark();
        panic!("a transform fails");
    });
    assert!(contained.is_err());
    assert!(!is_from_own_question(&lint));
}
