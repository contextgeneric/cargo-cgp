//! A compilation that a test runs inside its own process.

use std::sync::{Mutex, PoisonError};

use rustc_driver::{Callbacks, Compilation, catch_fatal_errors, compiler_entrypoint};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_session::config::Input;
use rustc_span::FileName;

use crate::cgp_flags::cgp_flags;

/// The file name that the compiler gives the source. No file of that name is read.
const FILE_NAME: &str = "source.rs";

/// Held for the length of a compilation, since the compiler and the emitter keep state that belongs
/// to the process.
static ONE_RUN: Mutex<()> = Mutex::new(());

/// Compile `source` as a library that depends on `cgp`, up to the end of the analysis, and run
/// `check` with its `TyCtxt`.
///
/// Postcondition: when the call returns, `check` has run once, to its end.
///
/// # Panics
///
/// Panics when `source` does not compile, and `check` does not run then. A panic of `check` passes
/// on to the caller.
pub fn with_tcx(source: &str, check: impl FnOnce(TyCtxt<'_>) + Send) {
    let mut callbacks = AfterAnalysis {
        source: source.to_owned(),
        check: Some(check),
    };
    let compiled = compile(&mut callbacks);
    assert!(
        compiled && callbacks.check.is_none(),
        "the source does not compile, as the errors above say:\n{source}"
    );
}

/// Compile `source` as [`with_tcx`] does, but only up to the end of name resolution, and run
/// `check` with its `TyCtxt`. The source may hold names that do not resolve, whose errors the
/// compiler prints.
///
/// Postcondition: when the call returns, `check` has run once, to its end.
///
/// # Panics
///
/// Panics when the compiler gives up before that, such as for a syntax error, and `check` does not
/// run then. A panic of `check` passes on to the caller.
pub fn with_expanded_tcx(source: &str, check: impl FnOnce(TyCtxt<'_>) + Send) {
    let mut callbacks = AfterExpansion {
        source: source.to_owned(),
        check: Some(check),
    };
    compile(&mut callbacks);
    assert!(
        callbacks.check.is_none(),
        "the source does not expand, as the errors above say:\n{source}"
    );
}

/// Compile `source` as [`with_expanded_tcx`] does, and run `check` with its `TyCtxt` when every
/// name resolves. The source need not type-check.
///
/// Postcondition: when the call returns, `check` has run once, to its end.
///
/// # Panics
///
/// Panics when a name does not resolve, and where [`with_expanded_tcx`] does.
pub fn with_resolved_tcx(source: &str, check: impl FnOnce(TyCtxt<'_>) + Send) {
    with_expanded_tcx(source, |tcx| {
        assert!(
            tcx.dcx().has_errors().is_none(),
            "a name of the source does not resolve, as the errors above say:\n{source}"
        );
        check(tcx);
    });
}

/// Run the compiler with `callbacks`, which give it its source, and say whether it ended without an
/// error.
fn compile(callbacks: &mut (dyn Callbacks + Send)) -> bool {
    let cgp_flags = cgp_flags();
    let mut args = vec!["rustc".to_owned(), FILE_NAME.to_owned()];
    args.extend(
        [
            "--crate-name=source",
            "--crate-type=lib",
            "--edition=2024",
            "--emit=metadata",
            "--cap-lints=allow",
            // The solver that the tool sets for a check, since the two give some answers
            // differently.
            "-Znext-solver=globally",
            // The compiler fixes once for the process whether it runs on threads. With two, a test
            // that sets the thread-safe mode can share the process.
            "-Zthreads=2",
        ]
        .map(str::to_owned),
    );
    args.extend_from_slice(cgp_flags);

    // A failed test poisons the lock, which says nothing about the next compilation.
    let one_run = ONE_RUN.lock().unwrap_or_else(PoisonError::into_inner);
    let result = catch_fatal_errors(|| compiler_entrypoint(&args, callbacks));
    drop(one_run);
    result.is_ok()
}

/// The compiler's input for `source`.
fn input(source: &str) -> Input {
    Input::Str {
        name: FileName::Custom(FILE_NAME.to_owned()),
        input: source.to_owned(),
    }
}

/// Gives the compiler its source, and runs the check when the analysis has found no error.
struct AfterAnalysis<F> {
    source: String,
    check: Option<F>,
}

impl<F: FnOnce(TyCtxt<'_>) + Send> Callbacks for AfterAnalysis<F> {
    fn config(&mut self, config: &mut Config) {
        config.input = input(&self.source);
    }

    fn after_analysis(&mut self, _compiler: &Compiler, tcx: TyCtxt<'_>) -> Compilation {
        // The compiler ends the analysis early for most errors, and not for one of its last checks,
        // such as the use of a private field.
        if tcx.dcx().has_errors().is_none()
            && let Some(check) = self.check.take()
        {
            check(tcx);
        }
        Compilation::Stop
    }
}

/// Gives the compiler its source, and runs the check once every name is resolved or reported.
struct AfterExpansion<F> {
    source: String,
    check: Option<F>,
}

impl<F: FnOnce(TyCtxt<'_>) + Send> Callbacks for AfterExpansion<F> {
    fn config(&mut self, config: &mut Config) {
        config.input = input(&self.source);
    }

    fn after_expansion(&mut self, _compiler: &Compiler, tcx: TyCtxt<'_>) -> Compilation {
        if let Some(check) = self.check.take() {
            check(tcx);
        }
        Compilation::Stop
    }
}
