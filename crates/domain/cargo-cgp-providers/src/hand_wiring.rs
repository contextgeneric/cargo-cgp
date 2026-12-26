//! Deciding whether a component is wired by an impl that the program wrote by hand.

use cargo_cgp_facts::{
    CanListWiringEntries, CanRenderTy, HasDefIdType, HasObligationType, HasTyType,
    HasWiringEntryType, WiringEntry,
};
use cgp::prelude::*;

use crate::WiringWithoutProviderFor;

/// Reading a requirement as one of CGP's `IsProviderFor`.
#[cgp_component(ProviderRequirementReader)]
#[use_type(HasObligationType.Obligation, HasTyType.Ty)]
pub trait CanReadProviderRequirement {
    /// The type that `requirement` is on, with its lifetimes erased, and the key of the component
    /// that it is about, when its trait is `IsProviderFor`. `None` for any other trait.
    fn provider_requirement(&self, requirement: Obligation) -> Option<(Ty, Ty)>;
}

/// Finding the `IsProviderFor` impl that CGP's macro writes beside an entry.
#[cgp_component(ProviderForImplFinder)]
#[use_type(HasTyType.Ty)]
pub trait CanFindProviderForImpl {
    /// Whether an impl of `IsProviderFor` is for `table`, a struct, an enum, or a union, and covers
    /// `component`, as [`CanMatchKey`] tells. An impl for `<T> Store<T>` counts for `Store<u8>`,
    /// and one for `Store<u16>` does not. Beyond that, the types are compared as
    /// [`CanListWiringEntries`] compares them.
    fn has_provider_for_impl(&self, table: Ty, component: Ty) -> bool;
}

/// Telling whether an entry is about a component.
#[cgp_component(KeyMatcher)]
#[use_type(HasTyType.Ty)]
pub trait CanMatchKey {
    /// Whether an impl for the key `key` covers `component`, the key of a component: `key` is the
    /// same struct, enum, or union, whatever its arguments are, or a type parameter, which stands
    /// for every key. Nothing covers a `component` of another kind.
    fn key_covers(&self, key: Ty, component: Ty) -> bool;
}

/// Reading the provider that an impl of the program names.
#[cgp_component(WrittenDelegateReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadWrittenDelegate {
    /// The type that the wiring entry of the impl `impl_did` maps its key to, with its lifetimes
    /// erased, when the source of this crate holds the impl itself. `None` when a macro wrote the
    /// impl or another crate has it, since the program then shows no impl to replace, and when the
    /// impl names no `Delegate`.
    fn written_delegate(&self, impl_did: DefId) -> Option<Ty>;
}

/// The cause behind a step whose only failing requirements are `failing`, all of them scaffolding
/// of CGP's macros: `context` wires a component by an impl of `DelegateComponent` alone, where
/// `delegate_components!` writes one of `IsProviderFor` beside it.
///
/// Postcondition: the component is that of the first requirement in `failing` that is one of
/// `IsProviderFor` on `context`. `None` when none is, and when `context` has such an impl for the
/// component, since the fault then lies with the provider that the entry names. The provider comes
/// from the first entry that covers the component.
///
/// Precondition: the lifetimes of `context` are erased, and that of [`CanRenderTy`].
#[cgp_fn(CanDecideHandWiring)]
#[uses(
    CanReadProviderRequirement,
    CanFindProviderForImpl,
    CanMatchKey,
    CanReadWrittenDelegate,
    CanListWiringEntries,
    CanRenderTy
)]
#[use_type(
    HasObligationType.Obligation,
    HasTyType.Ty,
    HasWiringEntryType.{open WiringEntry},
)]
pub fn wiring_without_provider_for(
    &self,
    failing: &[Obligation],
    context: Ty,
) -> Option<WiringWithoutProviderFor> {
    let component = failing.iter().find_map(|requirement| {
        let (owner, component) = self.provider_requirement(*requirement)?;
        (owner == context).then_some(component)
    })?;
    if self.has_provider_for_impl(context, component) {
        return None;
    }
    let delegate = self
        .wiring_entries(context)
        .iter()
        .find(|entry: &&WiringEntry| self.key_covers(entry.key, component))
        .and_then(|entry| self.written_delegate(entry.impl_did));
    Some(WiringWithoutProviderFor {
        component: self.render_ty(component),
        owner: self.render_ty(context),
        delegate: delegate.map(|delegate| self.render_ty(delegate)),
    })
}
