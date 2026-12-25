//! Telling the types that nothing settles, as facts.

use cargo_cgp_facts::HasObligationType;
use cargo_cgp_walk::{
    OpenTypeRecognizer, OpenTypeRecognizerComponent, TypeErrorRecognizer,
    TypeErrorRecognizerComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, TypeVisitableExt as _};

/// Looks for a placeholder, by which the resolver carries an open type.
#[cgp_impl(new FindPlaceholder)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> OpenTypeRecognizer {
    fn holds_open_type(&self, obligation: Obligation) -> bool {
        obligation.has_placeholders()
    }
}

/// Looks for the compiler's `{type error}`.
#[cgp_impl(new FindErrorType)]
#[use_type(HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>})]
impl<'tcx> TypeErrorRecognizer {
    fn holds_type_error(&self, obligation: Obligation) -> bool {
        obligation.references_error()
    }
}
