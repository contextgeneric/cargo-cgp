//! The compiler callbacks the driver installs.

use rustc_driver::Compilation;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;

use crate::config::BUG_REPORT_URL;
use crate::emitter::ReshapeNameResolutionErrors as _;
use crate::emitter_context::NamePassCx;
use crate::expand::{ExpandRequest, print_expansion};
use crate::{emitter, emitter_context};

/// The driver's [`rustc_driver::Callbacks`] implementation: `config` installs the [`emitter`] and
/// wraps the `required_analysis` query ([`emitter::override_required_analysis`]),
/// `after_expansion` runs the name-resolution passes in a check or prints the expansion
/// ([`crate::expand`]), and `after_analysis` transforms the diagnostics the analysis queued
/// ([`emitter::transform_deferred`]).
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/driver/program.md`.
pub struct CgpCallbacks {
    /// Set when the invocation carried the expand-mode flag, holding where to write the result.
    pub expand: Option<ExpandRequest>,
}

impl rustc_driver::Callbacks for CgpCallbacks {
    fn config(&mut self, config: &mut Config) {
        // Print a path in its shortest unambiguous form (`Option<String>` rather than
        // `std::option::Option<std::string::String>`), as rustc's own driver does; a compiler
        // embedded through `rustc_driver` otherwise prints full paths.
        config.opts.trimmed_def_paths = true;
        emitter_context::install(config, BUG_REPORT_URL);
        if self.expand.is_none() {
            // Queue the diagnostics of rustc's analysis, to transform them once it ends, with no
            // lock held.
            config.override_queries = Some(emitter::override_required_analysis);
        }
    }

    fn after_expansion(&mut self, compiler: &Compiler, tcx: TyCtxt<'_>) -> Compilation {
        let Some(request) = &self.expand else {
            // Name resolution is over, so the wiring entries its errors sit in can be read back.
            NamePassCx.reshape_name_resolution_errors(tcx);
            emitter::reshape_use_type_misspellings(tcx);
            emitter::drop_generated_name_suggestions(tcx);
            return Compilation::Continue;
        };

        print_expansion(&compiler.sess, tcx, request);

        // Nothing downstream is wanted: analyzing a crate we are only reading would cost a full
        // type-check for no output.
        Compilation::Stop
    }

    fn after_analysis(&mut self, _compiler: &Compiler, tcx: TyCtxt<'_>) -> Compilation {
        // The analysis of a crate that type-checks has returned, lint passes included.
        emitter::transform_deferred(tcx);
        Compilation::Continue
    }
}
