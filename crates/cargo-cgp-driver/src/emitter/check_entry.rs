//! Which diagnostics of the analysis's queue go ahead of the others.

use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

use crate::emitter::pipeline::HasSpanType;

/// Telling the diagnostics at a `check_components!` entry, over a compiler handle such as
/// `TyCtxt<'tcx>`. Of the reports of one mistake, the one there is shown, since the check is where
/// the user declared what the context must support.
#[cgp_component(CheckEntryPreferrer)]
#[use_type(HasSpanType.Span)]
pub trait CanPreferCheckEntry<Handle> {
    /// Whether a check entry sits at `span`. It may run compiler queries.
    fn is_check_entry(handle: Handle, span: Span) -> bool;
}

/// [`CanPreferCheckEntry::is_check_entry`] of a context whose type is not known.
pub type CheckEntryLookup = for<'tcx> fn(TyCtxt<'tcx>, rustc_span::Span) -> bool;
