//! Planning the error on a name that is the value of a wiring entry.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_similar::similar_name;
use cgp::prelude::*;

use crate::{
    CanListComponents, CanListProviderNames, CanReadWrittenKey, Component, EntryKey,
    HasComponentType, HasNameSlotType, HasNamesPlanType, HasNamesPlannerType, IsNameDeclared,
    NameAction, NamesPlanner, ProviderNotDeclared, UnresolvedWiringName,
};

/// The action for a name that is the value of the wiring entry `impl_did`, whose key is `key`.
#[cgp_fn]
#[uses(
    IsNameDeclared,
    CanListComponents,
    CanReadWrittenKey,
    CanListProviderNames
)]
#[use_type(
    HasDefIdType.DefId,
    HasNameSlotType.{open EntryKey},
    HasComponentType.{open Component},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open NameAction},
)]
pub fn plan_value_name(
    &self,
    planner: &mut NamesPlanner,
    name: &str,
    key: &EntryKey,
    impl_did: DefId,
) -> Option<Claim<NameAction>> {
    if planner
        .undeclared_in_cgp_impl
        .iter()
        .any(|known| known == name)
    {
        return Some(Claim::Drop);
    }
    if self.is_name_declared(planner, name) {
        return None;
    }
    let components = planner.components.get_or_insert_with(|| self.components());
    let written_key = self.written_key(impl_did)?;
    let of_key = components
        .iter()
        .find(|component| Some(component.marker) == key.item);
    let near_miss = of_key.and_then(|component| {
        let providers = self.provider_names(component.provider_trait);
        similar_name(name, providers.iter().map(String::as_str)).map(str::to_owned)
    });
    Some(Claim::Take(NameAction::Reword(
        UnresolvedWiringName::ProviderNotDeclared(ProviderNotDeclared {
            provider: name.to_owned(),
            key: written_key,
            near_miss,
        }),
    )))
}
