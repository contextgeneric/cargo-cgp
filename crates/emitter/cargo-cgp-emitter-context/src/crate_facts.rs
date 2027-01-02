//! The provider that asks the compiler about the crate.

use cargo_cgp_emitter::{CrateFactReader, CrateFactReaderComponent};
use cargo_cgp_rustc_ambiguous_names::ambiguous_type_names;
use cargo_cgp_rustc_handle::crate_uses_cgp;
use cargo_cgp_strip_paths::AmbiguousNames;
use cgp::prelude::*;
use rustc_middle::ty::tls;

/// Asks the compiler whose handle is in scope ([`crate_uses_cgp`], [`ambiguous_type_names`]), and
/// has no answer without one.
#[cgp_impl(new ReadCrateFactsFromTls)]
impl CrateFactReader {
    fn read_uses_cgp(&self) -> Option<bool> {
        tls::with_opt(|tcx| tcx.and_then(crate_uses_cgp))
    }

    fn read_ambiguous_names(&self, read_glob_items: bool) -> Option<AmbiguousNames> {
        tls::with_opt(|tcx| tcx.and_then(|tcx| ambiguous_type_names(tcx, read_glob_items)))
    }
}
