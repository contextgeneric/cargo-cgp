//! The compiler handle, as the providers that read the compiler take it from their context.

use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

/// A context that holds the compiler handle, in a field `tcx`.
#[cgp_auto_getter]
pub trait HasTcx<'tcx> {
    /// The compiler handle.
    fn tcx(&self) -> TyCtxt<'tcx>;
}
