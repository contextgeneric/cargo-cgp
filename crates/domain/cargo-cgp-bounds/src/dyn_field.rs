//! Deciding what a `UseDyn` component needs where its field's value lacks the generated dyn trait.

use cargo_cgp_facts::{
    CanDecodeSymbol, CanFindConsumerTrait, CanNameTrait, CanPrintTy, HasDefIdType, HasTraitRefType,
    HasTyType,
};
use cargo_cgp_partial::{CanReadPartial, HasPartialReadType, PartialRead};
use cgp::prelude::*;

use crate::{BoundHint, CanPrintBound};

/// A component that a field's value serves, over the context's types.
#[cgp_module(HasDynProviderType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod dyn_provider_types {
    use super::{HasDefIdType, HasTyType};

    /// An obligation `UseDyn<Tag>: ProviderTrait<Context, …>`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DynProvider {
        /// The trait of the obligation.
        pub provider_trait: DefId,
        /// The tag of the field, `Tag`.
        pub tag: Ty,
        /// The type that the field is read on: the first type argument of the trait after the
        /// provider.
        pub context: Ty,
    }
}

/// Reading an obligation on `UseDyn`.
#[cgp_component(DynProviderReader)]
#[use_type(HasTraitRefType.TraitRef, HasDynProviderType.DynProvider)]
pub trait CanReadDynProvider {
    /// The parts of `obligation` when it is on CGP's `UseDyn<Tag>`, whatever its trait is. `None`
    /// for any other type, a program's own struct of that name included, and when the trait takes
    /// no type, and so has no context.
    fn dyn_provider(&self, obligation: TraitRef) -> Option<DynProvider>;
}

/// Recognizing the trait of the objects that a `UseDyn` component calls.
#[cgp_component(DynTraitRecognizer)]
#[use_type(HasTraitRefType.TraitRef)]
pub trait CanRecognizeDynTrait {
    /// Whether the trait of `bound` has an impl for CGP's `AsDyn`, as the one that `#[derive_dyn]`
    /// generates for a component has. A trait that a program implements for `AsDyn` by hand counts
    /// too.
    fn is_generated_dyn_trait(&self, bound: TraitRef) -> bool;
}

/// What the field of a `UseDyn` component must hold, for the bound `bound` that the component's
/// impl puts on the field's value under the obligation `parent`.
///
/// Postcondition: `Some` only when `parent` is on `UseDyn` and `bound` asks for a generated dyn
/// trait. The impl's other bounds, such as the `Deref` of the value, get no hint, since the trait
/// object of the field is not about their trait.
///
/// - Where the context is a partial value, the hint is that it supports no dyn provider, since the
///   trait object of the field is over the struct, and not over its builder.
/// - Otherwise it names the field, the dyn trait, and the consumer trait of the component. `None`
///   when the tag of the field spells no name, as the position of a tuple's field does not, and
///   when the obligation's trait has no consumer trait.
///
/// Precondition: that of [`CanPrintBound`].
#[cgp_fn(CanDecideDynBoundHint)]
#[uses(
    CanReadDynProvider,
    CanRecognizeDynTrait,
    CanReadPartial,
    CanDecodeSymbol,
    CanFindConsumerTrait,
    CanNameTrait,
    CanPrintTy,
    CanPrintBound
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasPartialReadType.{open PartialRead},
    HasDynProviderType.{open DynProvider},
)]
pub fn dyn_bound_hint(&self, bound: TraitRef, parent: Option<TraitRef>) -> Option<BoundHint> {
    let DynProvider {
        provider_trait,
        tag,
        context,
    } = self.dyn_provider(parent?)?;
    if !self.is_generated_dyn_trait(bound) {
        return None;
    }
    if let Some(partial) = self.read_partial(context) {
        let PartialRead {
            kind,
            target,
            members,
        } = partial;
        return Some(BoundHint::DynOnPartial {
            context: members.value(kind, self.print_ty(target)),
        });
    }
    let consumer = self.consumer_trait_of(provider_trait, None)?;
    Some(BoundHint::DynField {
        field: self.decode_symbol(tag)?,
        dyn_trait: self.print_bound_trait(bound),
        consumer: self.trait_name(consumer),
    })
}
