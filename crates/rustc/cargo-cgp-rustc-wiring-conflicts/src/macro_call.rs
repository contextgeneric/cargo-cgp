//! Telling from the compiler what one macro call wrote.

use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_wiring_conflicts::{MacroCallComparer, MacroCallComparerComponent};
use cgp::prelude::*;
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// Compares the expansions of the two spans. The compiler gives each macro call one of its own.
#[cgp_impl(new CompareExpansions)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span})]
impl<'tcx> MacroCallComparer {
    fn is_of_same_call(&self, impl_did: DefId, span: Span) -> bool {
        self.tcx().def_span(impl_did).ctxt() == span.ctxt()
    }
}
