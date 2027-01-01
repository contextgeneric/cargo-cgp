//! The requirements that a wiring entry leaves unprovable when a name in it does not resolve.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{CanNameItem, HasDefIdType};
use cargo_cgp_item_names::CAN_USE_COMPONENT_TRAIT;
use cargo_cgp_stage::{UnprovableContext, UnprovableRequirement};
use cgp::prelude::*;

use crate::{
    CanFindKeyedConsumer, CanFindOtherEntry, CanListComponents, CanListNameSlots,
    CanListParamNames, CanPrintRequirement, CanRecognizeStatementKey, Component, ComponentMeant,
    EntryKey, HasComponentType, HasNameSlotType, HasNamesPlanType, HasNamesPlannerType,
    HasShortNameType, NameSlot, NamesPlanner, OtherEntry, ShortName, ShortNamesMeant,
    UnresolvedNameCandidate,
};

/// Records what each entry with the name of `candidate` leaves unprovable, once, whatever becomes
/// of the error on the name, since the name resolves to nothing either way. An entry without a
/// value leaves its key's component unprovable, and one without a key the component that the key
/// means, which in a `type` statement is that of the abstract type.
///
/// A macro of the program can write several entries at one place, and the name can resolve in the
/// module of one of them. That entry is wired, so it records nothing.
///
/// A component that the context also wires by another entry is left out for a key: its overflow has
/// a cause of its own, such as a cycle. Where another entry wires it for some types of the context
/// alone, the requirement is recorded for the context as the entry writes it, and for no other
/// instance ([`UnprovableRequirements`]).
#[cgp_fn]
#[uses(
    CanListNameSlots,
    CanListComponents,
    CanNameItem,
    CanFindOtherEntry,
    CanRecognizeStatementKey,
    ComponentMeant,
    ShortNamesMeant,
    UnprovableRequirements
)]
#[use_type(
    HasDefIdType.DefId,
    HasNameSlotType.{open NameSlot, open EntryKey},
    HasComponentType.{open Component},
    HasShortNameType.{open ShortName},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open UnresolvedNameCandidate},
)]
pub fn record_unprovable(&self, planner: &mut NamesPlanner, candidate: &UnresolvedNameCandidate) {
    for slot in self.name_slots_at(candidate.span) {
        let (impl_did, markers): (DefId, Vec<DefId>) = match slot {
            NameSlot::Value { key, impl_did }
            | NameSlot::Inside {
                key,
                impl_did,
                in_value: true,
                ..
            } => (impl_did, key.item.into_iter().collect()),
            NameSlot::Key { key, impl_did } if key.item.is_none() && key.trait_did.is_none() => {
                let mut markers = Vec::new();
                if self.is_statement_key(impl_did, candidate.span) {
                    let meant = self.short_names_meant(planner, &candidate.name, impl_did);
                    markers.extend(meant.iter().map(|short_name| short_name.marker));
                }
                if markers.is_empty()
                    && let Some(meant) = self.component_meant(planner, &candidate.name)
                {
                    let components = planner.components.get_or_insert_with(|| self.components());
                    let named = components.iter().map(|component| component.marker);
                    markers.extend(named.filter(|&marker| self.item_name(marker) == meant.name()));
                }
                markers.retain(|&marker| self.other_entry(impl_did, marker) != OtherEntry::ForSame);
                (impl_did, markers)
            }
            _ => continue,
        };
        for marker in markers {
            for requirement in self.unprovable_requirements(marker, impl_did) {
                if !planner.overflow_requirements.contains(&requirement) {
                    planner.overflow_requirements.push(requirement);
                }
            }
        }
    }
}

/// The requirements that the wiring entry `impl_did` leaves unprovable when it wires the component
/// of the key `marker` to nothing. The entry's context implements the consumer trait (`Person:
/// CanGreet`, what a call reports), and uses the component (`Person:
/// CanUseComponent<GreeterComponent`, what a check reports, closed by `>` or followed by the
/// parameters it checks). None for a key that names no component.
///
/// Postcondition: a context with parameters stands for each of its instances, unless another entry
/// wires the component for some of them. An overflow on such an instance can have a cause of its
/// own, so the context then stands for itself alone.
#[cgp_fn]
#[uses(
    CanFindKeyedConsumer,
    CanPrintRequirement,
    CanListParamNames,
    CanFindOtherEntry
)]
#[use_type(HasDefIdType.DefId)]
pub fn unprovable_requirements(
    &self,
    marker: DefId,
    impl_did: DefId,
) -> Vec<UnprovableRequirement> {
    let Some(consumer) = self.consumer_trait_keyed_by(marker) else {
        return Vec::new();
    };
    let context = self.print_self_type(impl_did);
    let params = self.param_names(impl_did);
    let context = if params.is_empty() || self.other_entry(impl_did, marker) != OtherEntry::None {
        UnprovableContext::Exactly(context)
    } else {
        UnprovableContext::AnyInstanceOf { context, params }
    };
    let consumer = self.print_item(consumer);
    let marker = self.print_item(marker);
    let use_of_component = format!("{CAN_USE_COMPONENT_TRAIT}<{marker}");
    [consumer, use_of_component]
        .map(|required| UnprovableRequirement {
            context: context.clone(),
            required,
        })
        .to_vec()
}
