//! Leaving out a warning that the tool's own questions to the trait solver cause.
//!
//! The transforms ask the solver about steps of a lookup that rustc never asks about alone. Such a
//! question can go past the recursion limit where the program does not, and rustc then warns as if
//! the program had asked it.

use std::cell::Cell;
use std::marker::PhantomData;

use rustc_errors::DiagInner;
use rustc_lint_defs::builtin::RECURSION_DEPTH_EXCEEDING_LIMIT;

thread_local! {
    /// Whether this thread is transforming the queue, so what rustc emits on it answers a question
    /// of the tool.
    static TRANSFORMING: Cell<bool> = const { Cell::new(false) };
}

/// Marks the thread as one that transforms the queue, for as long as the value lives. A transform
/// can unwind, and the mark goes then too, so it hides no later warning of the program.
pub struct TransformingHere {
    /// Whether the thread was marked before.
    outer: bool,
    /// Keeps the value on the thread that it marks, since dropping it takes that mark back.
    of_this_thread: PhantomData<*const ()>,
}

impl TransformingHere {
    /// Mark this thread.
    pub fn mark() -> Self {
        Self {
            outer: TRANSFORMING.replace(true),
            of_this_thread: PhantomData,
        }
    }
}

impl Drop for TransformingHere {
    fn drop(&mut self) {
        TRANSFORMING.set(self.outer);
    }
}

/// Whether `diag`, which has just arrived on this thread, is a warning that a question of the tool
/// caused, for the emitter to leave out.
///
/// The thread is a part of the test, since another one can emit a warning of the program meanwhile.
/// The name of the lint is not enough either, since rustc gives it for some programs itself. It
/// does so while it checks the crate, before the queue is transformed.
///
/// Postcondition: `true` exactly when `diag` is the lint `recursion_depth_exceeding_limit` and a
/// [`TransformingHere`] of this thread is alive.
pub fn is_from_own_question(diag: &DiagInner) -> bool {
    TRANSFORMING.get() && is_recursion_limit_lint(diag)
}

/// Whether `diag` is the lint on a requirement past the recursion limit. The compiler keeps the
/// name of a lint private, so the name is read from the text of its `Debug` output.
fn is_recursion_limit_lint(diag: &DiagInner) -> bool {
    diag.is_lint.as_ref().is_some_and(|lint| {
        let quoted = format!("\"{}\"", RECURSION_DEPTH_EXCEEDING_LIMIT.name_lower());
        format!("{lint:?}").to_lowercase().contains(&quoted)
    })
}
