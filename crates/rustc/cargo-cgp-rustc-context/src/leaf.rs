//! The leaf classifier: the cases that turn an unmet requirement into the cause that the emitter
//! words, in the order in which the compiler's context asks them, and the causes that a requirement
//! states by what its impl lacks.

use cargo_cgp_bounds::{
    ClassifyAbstractTypeBound, ClassifyAssocType, ClassifyOrdinaryBound, ClassifyRemainingMismatch,
};
use cargo_cgp_claim::FirstTake;
use cargo_cgp_data::{ClassifyDataBound, ClassifyUnknownField, ClassifyUnsetField};
use cargo_cgp_dispatch::ClassifyPayload;
use cargo_cgp_errors::ClassifySource;
use cargo_cgp_fields::{ClassifyCopiedField, ClassifyField, FindCopiedFieldNotCopy};
use cargo_cgp_leaf_case::{
    FailedCheckExplainerComponent, LeafCaseClassifierComponent, OwnCauseFinderComponent,
};
use cargo_cgp_providers::{ClassifyUnmetLookup, ExplainHandWiring};
use cargo_cgp_wiring::ClassifyNamespaceLookup;
use cgp::prelude::*;

use crate::RustcCx;

// The first case that claims a requirement decides it, so each comes before those that would take
// its requirements for something else. The walk never asks about an unmet `CanUseComponent` or
// `IsProviderFor`, which it drops as plumbing before descending.
delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        LeafCaseClassifierComponent: FirstTake<Product![
            ClassifyUnknownField,
            ClassifyDataBound,
            // A mismatch of an associated type: that of a field that is read by value, then that of
            // any trait but `HasField`.
            ClassifyCopiedField,
            ClassifyAssocType,
            // A trait that is not met, by what it asks for. A lookup in a table has the form of one
            // in a namespace, and a field that is not set yet that of a missing one.
            ClassifyUnmetLookup,
            ClassifyNamespaceLookup,
            ClassifyUnsetField,
            ClassifyField,
            // The type of a field whose tag names none.
            ClassifyRemainingMismatch,
            ClassifyPayload,
            // A bound on the type that a context binds an abstract type to. It comes before one on
            // an error kind, since only its message names the abstract type.
            ClassifyAbstractTypeBound,
            ClassifySource,
            // Any that is left.
            ClassifyOrdinaryBound,
        ]>,
        OwnCauseFinderComponent: FindCopiedFieldNotCopy,
        FailedCheckExplainerComponent: ExplainHandWiring,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        LeafCaseClassifierComponent,
        OwnCauseFinderComponent,
        FailedCheckExplainerComponent,
    }
}
