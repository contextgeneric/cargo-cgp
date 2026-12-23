//! The provider that asks the compiler about the crate.

use cargo_cgp_error_processing::AmbiguousNames;
use cgp::prelude::*;
use rustc_middle::ty::tls;

use crate::emitter::{CrateFactReader, CrateFactReaderComponent};
use crate::{detect, resolve};

/// Asks the compiler whose handle is in scope ([`resolve::query::crate_uses_cgp`],
/// [`detect::ambiguous_type_names`]), and has no answer without one.
#[cgp_impl(new ReadCrateFactsFromTls)]
impl CrateFactReader {
    fn read_uses_cgp(&self) -> Option<bool> {
        tls::with_opt(|tcx| tcx.and_then(resolve::query::crate_uses_cgp))
    }

    fn read_ambiguous_names(&self, read_glob_items: bool) -> Option<AmbiguousNames> {
        tls::with_opt(|tcx| tcx.and_then(|tcx| detect::ambiguous_type_names(tcx, read_glob_items)))
    }
}
