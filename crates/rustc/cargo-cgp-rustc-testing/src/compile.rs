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

/// Held for the length of a compilation, since the compiler and the driver keep state that belongs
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
    let cgp_flags = cgp_flags();
    let mut args = vec!["rustc".to_owned(), FILE_NAME.to_owned()];
    args.extend(
        [
            "--crate-name=source",
            "--crate-type=lib",
            "--edition=2024",
            "--emit=metadata",
            "--cap-lints=allow",
            // The compiler fixes once for the process whether it runs on threads, as a user's check
            // does by default. A test that needs its thread-safe mode can then share the process.
            "-Zthreads=2",
        ]
        .map(str::to_owned),
    );
    args.extend_from_slice(cgp_flags);
    let mut callbacks = AfterAnalysis {
        source: source.to_owned(),
        check: Some(check),
    };

    // A failed test poisons the lock, which says nothing about the next compilation.
    let one_run = ONE_RUN.lock().unwrap_or_else(PoisonError::into_inner);
    let result = catch_fatal_errors(|| compiler_entrypoint(&args, &mut callbacks));
    drop(one_run);

    assert!(
        result.is_ok() && callbacks.check.is_none(),
        "the source does not compile, as the errors above say:\n{source}"
    );
}

/// Gives the compiler its source, and runs the check when the analysis has found no error.
struct AfterAnalysis<F> {
    source: String,
    check: Option<F>,
}

impl<F: FnOnce(TyCtxt<'_>) + Send> Callbacks for AfterAnalysis<F> {
    fn config(&mut self, config: &mut Config) {
        config.input = Input::Str {
            name: FileName::Custom(FILE_NAME.to_owned()),
            input: self.source.clone(),
        };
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
