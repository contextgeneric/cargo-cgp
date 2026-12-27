//! Planning the error on a name inside an `@`-path.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

use crate::{
    EntryKey, HasNameSlotType, HasNamesPlanType, HasNamesPlannerType, IsNameDeclared, NameAction,
    NameSlot, NamesPlanner, PathTypeNotDeclared, PlanComponentNamed, UnresolvedWiringName,
};

/// The action for a name at `span` inside an `@`-path, whose place is `slot`. A name that a path
/// reported already is dropped, in whichever entry and wherever in the path it is.
///
/// Precondition: `slot` is a place inside a path. Any other gives `None`.
#[cgp_fn]
#[uses(IsNameDeclared, PlanComponentNamed)]
#[use_type(
    HasSpanType.Span,
    HasNameSlotType.{open NameSlot, open EntryKey},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open NameAction},
)]
pub fn plan_path_name(
    &self,
    planner: &mut NamesPlanner,
    name: &str,
    slot: &NameSlot,
    span: Span,
) -> Option<Claim<NameAction>> {
    let NameSlot::Inside {
        impl_did,
        whole_segment,
        ..
    } = slot
    else {
        return None;
    };
    if planner.reported_in_paths.iter().any(|known| known == name) {
        return Some(Claim::Drop);
    }
    if *whole_segment
        && let Some(action) = self.plan_component_named(planner, name, *impl_did, span)
    {
        planner.reported_in_paths.push(name.to_owned());
        return Some(Claim::Take(action));
    }
    if self.is_name_declared(planner, name) {
        return None;
    }
    planner.reported_in_paths.push(name.to_owned());
    Some(Claim::Take(NameAction::RewordHeader(
        UnresolvedWiringName::PathTypeNotDeclared(PathTypeNotDeclared {
            name: name.to_owned(),
            whole_segment: *whole_segment,
        }),
    )))
}
