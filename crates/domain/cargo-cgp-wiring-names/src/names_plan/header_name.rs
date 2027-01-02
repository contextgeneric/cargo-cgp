//! Planning the error on a name in a provider's header: the derived component, or the provider.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    COMPONENT_IMPORT_FIX_MESSAGE, CanFindProviderHeader, CgpImplProviderNotDeclared,
    HasNamesPlanType, HasNamesPlannerType, HasProviderHeaderType, HeaderComponentMistake,
    ImportFix, IsNameDeclared, NameAction, NamesPlanner, ProviderHeader, UnresolvedNameCandidate,
    UnresolvedWiringName,
};

/// The action for a name in no wiring entry: the component that a provider header derives, or
/// `None` when no such header is there.
#[cgp_fn]
#[uses(CanFindProviderHeader, HeaderComponentMistake, ImportFix)]
#[use_type(
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasProviderHeaderType.{open ProviderHeader},
    HasNamesPlanType.{open UnresolvedNameCandidate, open NameAction},
)]
pub fn plan_header_name(
    &self,
    candidate: &UnresolvedNameCandidate,
    repeat: bool,
) -> Option<Claim<NameAction>> {
    let UnresolvedNameCandidate { span, name, module } = candidate;
    let header: ProviderHeader = self.provider_header_at(*span)?;
    if repeat {
        return Some(Claim::Drop);
    }
    let mistake = self.header_component_mistake(&header, name, module.as_deref())?;
    let fix: Option<Suggestion> = match &mistake {
        UnresolvedWiringName::ComponentNotImported(name) => {
            let message = COMPONENT_IMPORT_FIX_MESSAGE;
            self.import_fix(header.impl_did, header.marker, &name.path, message, *span)
        }
        _ => None,
    };
    Some(Claim::Take(Self::new_name_action(mistake, fix)))
}

/// The action for a name that is the provider of a `#[cgp_impl]` header, or `None` when a type of
/// the name is declared elsewhere.
#[cgp_fn]
#[uses(IsNameDeclared)]
#[use_type(HasNamesPlannerType.{open NamesPlanner}, HasNamesPlanType.{open NameAction})]
pub fn plan_provider_name(&self, planner: &mut NamesPlanner, name: &str) -> Option<NameAction> {
    if self.is_name_declared(planner, name) {
        return None;
    }
    let provider = name.to_owned();
    Some(NameAction::Reword(
        UnresolvedWiringName::CgpImplProviderNotDeclared(CgpImplProviderNotDeclared { provider }),
    ))
}
