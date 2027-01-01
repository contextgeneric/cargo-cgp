//! Planning what to do with the name-resolution errors of the wiring entries and `#[cgp_impl]`
//! headers.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

use crate::{
    EntryKey, HasNameSlotType, HasNamesPlanType, HasNamesPlannerType, IsNameDeclared, NameAction,
    NameSlot, NameSlotAt, NamesPlanner, PlanHeaderName, PlanKeyName, PlanPathName,
    PlanProviderName, PlanValueName, RecordUnprovable, UnresolvedNameCandidate,
    UnresolvedNamesPlan,
};

/// The action for each name-resolution `E0425` "cannot find type `name`", in the order given. A
/// name outside a wiring entry, a `#[cgp_impl]` header's provider, or a provider header's derived
/// component gets `None` and stays as the compiler wrote it, repeats included. A provider header's
/// derived component is one not imported, not re-exported by the module the header names, or not
/// the trait's component at all. Only that position takes the ``in module`` form, since a path
/// written in a wiring entry is the reader's own. Within them, a repeat of an earlier diagnostic at
/// the same span is dropped, a wiring value naming the provider a `#[cgp_impl]` header also fails
/// to declare is dropped as that header's consequence, and a name no rule explains gets `None`. A
/// type inside an `@`-path of a key or value is a component that needs an import, one that its
/// crate does not export, or a type never declared, and a later one of the same name is dropped as
/// a repeat. The name of an abstract type in a `type` statement is reported in each statement. A
/// value, a `#[cgp_impl]` provider, or a path type that names a type declared elsewhere was not
/// imported, so it gets `None`, and so does a key that is only close to a component's name.
#[cgp_fn]
#[uses(
    NameSlotAt,
    IsNameDeclared,
    RepeatsEarlierName,
    RecordUnprovable,
    PlanHeaderName,
    PlanKeyName,
    PlanValueName,
    PlanProviderName,
    PlanPathName,
    HasNamesPlannerType
)]
#[use_type(
    HasSpanType.Span,
    HasNameSlotType.{open NameSlot, open EntryKey},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open UnresolvedNameCandidate, open NameAction, open UnresolvedNamesPlan},
)]
pub fn plan_unresolved_names(&self, candidates: &[UnresolvedNameCandidate]) -> UnresolvedNamesPlan {
    let slots: Vec<Option<NameSlot>> = candidates
        .iter()
        .map(|candidate| match candidate.module {
            None => self.name_slot_at(candidate.span),
            Some(_) => None,
        })
        .collect();
    let mut planner: NamesPlanner = Self::new_names_planner();
    for (candidate, slot) in candidates.iter().zip(&slots) {
        if let Some(NameSlot::CgpImplProvider) = slot
            && !self.is_name_declared(&mut planner, &candidate.name)
        {
            planner.undeclared_in_cgp_impl.push(candidate.name.clone());
        }
    }

    let mut actions: Vec<Option<Claim<NameAction>>> = Vec::new();
    for (index, (candidate, slot)) in candidates.iter().zip(&slots).enumerate() {
        let repeat = self.repeats_earlier_name(candidates, index);
        let UnresolvedNameCandidate { span, name, .. } = candidate;
        if candidate.module.is_none() && !repeat {
            self.record_unprovable(&mut planner, candidate);
        }
        actions.push(match slot {
            None => self.plan_header_name(candidate, repeat),
            Some(_) if repeat => Some(Claim::Drop),
            Some(NameSlot::Key { impl_did, .. }) => self
                .plan_key_name(&mut planner, name, *impl_did, *span)
                .map(Claim::Take),
            Some(NameSlot::Value { key, impl_did }) => {
                self.plan_value_name(&mut planner, name, key, *impl_did)
            }
            Some(NameSlot::CgpImplProvider) => {
                self.plan_provider_name(&mut planner, name).map(Claim::Take)
            }
            Some(slot @ NameSlot::Inside { .. }) => {
                self.plan_path_name(&mut planner, name, slot, *span)
            }
        });
    }
    UnresolvedNamesPlan {
        actions,
        overflow_requirements: planner.overflow_requirements,
    }
}

/// Whether the candidate at `index` repeats an earlier one: the same name at the same span, with
/// the same module. Two names that one macro writes at one place have spans of their own.
#[cgp_fn]
#[use_type(HasSpanType.Span, HasNamesPlanType.{open UnresolvedNameCandidate})]
pub fn repeats_earlier_name(&self, candidates: &[UnresolvedNameCandidate], index: usize) -> bool
where
    Span: PartialEq,
{
    let candidate = &candidates[index];
    candidates[..index].iter().any(|earlier| {
        earlier.span == candidate.span
            && earlier.name == candidate.name
            && earlier.module == candidate.module
    })
}
