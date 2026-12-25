//! The provider that recognizes a check entry.

use cargo_cgp_emitter::{CheckEntryPreferrer, CheckEntryPreferrerComponent};
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_rustc_check_anchors::check_entry_obligation;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

/// Prefers the diagnostics whose caret is an entry that the resolver reads an obligation from.
#[cgp_impl(new PreferEntryWithObligation)]
#[use_type(HasSpanType.{Span = Span})]
impl<'tcx> CheckEntryPreferrer<TyCtxt<'tcx>> {
    fn is_check_entry(tcx: TyCtxt<'tcx>, span: Span) -> bool {
        check_entry_obligation(tcx, span).is_some()
    }
}
