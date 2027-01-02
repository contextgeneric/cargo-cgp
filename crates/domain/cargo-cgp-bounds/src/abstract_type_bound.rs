//! Naming the cause that a context binds an abstract type to a type without one of its bounds.

use cargo_cgp_facts::{
    BoundParts, BoundType, CanFindBoundType, CanNameItem, CanNameTrait, CanPrintTy,
    CanReadBoundParts, CanReadComponentKey, HasBoundPartsType, HasBoundTypeType, HasTraitRefType,
    HasTyType,
};
use cargo_cgp_phrase::with_arguments;
use cgp::prelude::*;

use crate::{AbstractTypeBound, CanPrintBound};

/// What an obligation on CGP's `UseType` says, over the context's types.
#[cgp_module(HasUseTypeProviderType)]
#[use_type(HasTyType.Ty)]
pub mod use_type_provider_types {
    use super::HasTyType;

    /// An obligation `UseType<T>: ProviderTrait<Context, Params…>`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UseTypeProvider {
        /// The type that the provider gives, `T`, with its lifetimes erased.
        pub ty: Ty,
        /// The context that the provider serves, with its lifetimes erased.
        pub context: Ty,
        /// The type parameters of the component after the context.
        pub params: Vec<Ty>,
    }
}

/// Reading the type that `UseType` gives a context.
#[cgp_component(UseTypeReader)]
#[use_type(HasTraitRefType.TraitRef, HasUseTypeProviderType.UseTypeProvider)]
pub trait CanReadUseType {
    /// The parts of `obligation` when it is on CGP's `UseType`, or `None` for any other type, and
    /// for a trait without a type argument.
    ///
    /// Any trait with a type argument has an answer, so a decision has to know that it is a
    /// component's.
    fn use_type_provider(&self, obligation: TraitRef) -> Option<UseTypeProvider>;
}

/// The cause that `bound`, which does not hold under the obligation `parent`, is one that an
/// abstract type requires of the type that a context binds it to.
///
/// Postcondition: `Some` exactly when `parent` is `UseType<T>` as the provider of an abstract type,
/// and `bound` is on that `T`. A bound further down, such as `T: Copy` below `Option<T>: Copy`, is
/// on another type than the context binds, and so is one on a part of `T`.
///
/// Precondition: no other kind of cause describes `bound` more closely, and that of
/// [`CanPrintBound`].
#[cgp_fn(CanNameAbstractTypeBound)]
#[uses(
    CanReadUseType,
    CanReadBoundParts,
    CanReadComponentKey,
    CanFindBoundType,
    CanNameItem,
    CanNameTrait,
    CanPrintTy,
    CanPrintBound
)]
#[use_type(
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasBoundPartsType.{open BoundParts},
    HasBoundTypeType.{open BoundType},
    HasUseTypeProviderType.{open UseTypeProvider},
)]
pub fn abstract_type_bound(
    &self,
    bound: TraitRef,
    parent: Option<TraitRef>,
) -> Option<AbstractTypeBound> {
    let parent = parent?;
    let provider: UseTypeProvider = self.use_type_provider(parent)?;
    let required_of: BoundParts = self.bound_parts(bound);
    if required_of.owner != provider.ty {
        return None;
    }
    let provided: BoundParts = self.bound_parts(parent);
    let key = self.component_key_of(provided.trait_did)?;
    let abstract_type: BoundType = self.bound_type(key)?;
    let is_own_key = self.bound_type(provider.ty).as_ref() == Some(&abstract_type);
    let params: Vec<String> = provider
        .params
        .into_iter()
        .map(|param| self.print_ty(param))
        .collect();
    Some(AbstractTypeBound {
        name: self.item_name(abstract_type.assoc),
        trait_name: with_arguments(&self.trait_name(abstract_type.consumer), &params),
        context: self.print_ty(provider.context),
        ty: self.print_ty(provider.ty),
        required: self.print_bound_trait(bound),
        is_own_key,
    })
}
