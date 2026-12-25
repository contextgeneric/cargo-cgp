//! The place of a definition, as a fact.

use cargo_cgp_facts::{DefinitionLocator, DefinitionLocatorComponent, HasDefIdType, HasSpanType};
use cgp::prelude::*;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::resolve::query::HasTcx;

/// Reads the span that the compiler points a message at.
#[cgp_impl(new ReadDefSpan)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span})]
impl<'tcx> DefinitionLocator {
    fn definition_span(&self, item: DefId) -> Span {
        self.tcx().def_span(item)
    }
}
