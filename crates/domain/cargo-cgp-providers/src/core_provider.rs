//! Deciding what serves a place that one of CGP's own providers cannot.

use cargo_cgp_facts::{
    CanFindConsumerTrait, CanNameTrait, CanReadComponentKey, CanReadComponentParams, CanRenderTy,
    HasDefIdType, HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    CanCheckSlot, CanReadProviderSlot, CoreProviderHint, HasProviderSlotType, ProviderSlot,
};

/// A provider of CGP's own, which implements a component's trait only where the component asks for
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreProvider {
    /// `UseField<Tag>`, which implements a getter with one method.
    UseField,
    /// `UseDelegate<Table>`, which implements a component with `#[derive_delegate]`.
    UseDelegate,
    /// `UseDispatch`, which implements a component with `#[derive_dispatch]`.
    UseDispatch,
    /// `UseDyn<Tag>`, which implements a component with `#[derive_dyn]`.
    UseDyn,
}

/// Recognizing CGP's own providers, as a wired type and among the impls of a trait.
#[cgp_component(CoreProviderReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadCoreProvider {
    /// Which of CGP's own providers `ty` is, whatever its arguments are. A program's own struct of
    /// the same name is none.
    fn core_provider(&self, ty: Ty) -> Option<CoreProvider>;

    /// The type `UseFields`, when an impl of the trait `provider_trait` is written for it, as
    /// `#[cgp_getter]` writes one.
    fn use_fields_for(&self, provider_trait: DefId) -> Option<Ty>;

    /// Whether an impl of the trait `provider_trait` is written for `RedirectLookup`, by which an
    /// `open` statement looks the component up.
    fn has_redirect_impl(&self, provider_trait: DefId) -> bool;
}

/// What serves the place of `parent`, an obligation on one of CGP's own providers that has no impl
/// of the trait.
///
/// Postcondition: each answer is confirmed against the program:
///
/// - for `UseField`, `UseFields` serves the place;
/// - for `UseDelegate`, the component has a parameter to dispatch on, and `open` can route it;
/// - for `UseDispatch` and `UseDyn`, the component has a consumer trait to put the attribute on.
///
/// `None` for any other type, and when `parent` holds a type that is not known.
///
/// Precondition: the wired type has no impl of the trait, so that a component which carries the
/// attribute and fails for another reason is never told to add it, and that of [`CanRenderTy`].
#[cgp_fn(CanDecideCoreProviderHint)]
#[uses(
    CanReadProviderSlot,
    CanReadCoreProvider,
    CanCheckSlot,
    CanReadComponentKey,
    CanReadComponentParams,
    CanFindConsumerTrait,
    CanRenderTy,
    CanNameTrait
)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProviderSlotType.{open ProviderSlot},
)]
pub fn core_provider_hint(&self, parent: TraitRef) -> Option<CoreProviderHint> {
    let slot: ProviderSlot = self.provider_slot(parent)?;
    let provider_trait = slot.provider_trait;
    let consumer = || {
        let consumer = self.consumer_trait_of(provider_trait, None)?;
        Some(self.trait_name(consumer))
    };
    match self.core_provider(slot.provider)? {
        CoreProvider::UseField => {
            let use_fields = self.use_fields_for(provider_trait)?;
            self.serves(&slot, use_fields)
                .then_some(CoreProviderHint::UseFields)
        }
        CoreProvider::UseDelegate => {
            if !self.has_redirect_impl(provider_trait) {
                return None;
            }
            let key = self.component_key_of(provider_trait)?;
            let params = self.component_params(key);
            (!params.is_empty()).then(|| CoreProviderHint::OpenDispatch {
                component: self.render_ty(key),
                params,
            })
        }
        CoreProvider::UseDispatch => Some(CoreProviderHint::DeriveDispatch {
            consumer: consumer()?,
        }),
        CoreProvider::UseDyn => Some(CoreProviderHint::DeriveDyn {
            consumer: consumer()?,
        }),
    }
}
