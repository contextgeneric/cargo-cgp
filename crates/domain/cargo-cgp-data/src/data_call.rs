//! Finding the call that a `help` names in place of a failed one, or before it.

use cargo_cgp_facts::{
    CanCheckHolds, CanFindImportPath, HasDefIdType, HasObligationType, HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::SuggestedCall;

/// A call that a program could make, over the context's types.
#[cgp_module(HasDataCallType)]
#[use_type(HasDefIdType.DefId, HasObligationType.Obligation)]
pub mod data_call_types {
    use super::{HasDefIdType, HasObligationType};

    /// The call of a trait's method on a value.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DataCall {
        /// The trait whose method is called.
        pub trait_did: DefId,
        /// The requirement that the value implements the trait, which the call needs to hold.
        pub obligation: Obligation,
    }
}

/// Naming the method that a trait is called by.
#[cgp_component(OnlyMethodNamer)]
#[prefix(@cargo_cgp.data in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameOnlyMethod {
    /// The name of the one method that the trait `trait_did` declares, such as `downcast` for
    /// `CanDowncast`, or `None` when it declares none or several.
    fn only_method(&self, trait_did: DefId) -> Option<String>;
}

/// Finding the conversion of a builder to one whose fields are optional.
#[cgp_component(OptionalConversionFinder)]
#[prefix(@cargo_cgp.data in DefaultNamespace)]
#[use_type(HasTyType.Ty, HasDataCallType.DataCall)]
pub trait CanFindOptionalConversion {
    /// The call of CGP's `ToOptional` on a value of the type `builder`, or `None` when the program
    /// has no such trait. The requirement of the call need not hold.
    ///
    /// Precondition: `builder` holds no lifetime that a `for<'a>` around it introduces.
    fn optional_conversion(&self, builder: Ty) -> Option<DataCall>;
}

/// Finding the operation that a partial value takes.
#[cgp_component(PartialCounterpartFinder)]
#[prefix(@cargo_cgp.data in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasDataCallType.DataCall)]
pub trait CanFindPartialCounterpart {
    /// The call that does to a builder or an extractor what `called` does to a struct or an enum,
    /// on the same types: that of CGP's `CanDowncastFields` for its `CanDowncast`. `None` for any
    /// other operation. The requirement of the call need not hold.
    ///
    /// Precondition: `called` holds no lifetime that a `for<'a>` around it introduces.
    fn partial_counterpart(&self, called: TraitRef) -> Option<DataCall>;
}

/// The `call` as a `help` names it, in place of the method `replaces` where there is one.
///
/// Postcondition: `Some` exactly when the requirement of the call holds, and its trait has one
/// method.
#[cgp_fn(CanSuggestCall)]
#[uses(CanCheckHolds, CanNameOnlyMethod, CanFindImportPath)]
#[use_type(HasDataCallType.{open DataCall})]
pub fn suggested_call(&self, call: DataCall, replaces: Option<String>) -> Option<SuggestedCall> {
    if !self.holds(call.obligation) {
        return None;
    }
    Some(SuggestedCall {
        method: self.only_method(call.trait_did)?,
        replaces,
        trait_path: self.import_path(call.trait_did, None),
    })
}
