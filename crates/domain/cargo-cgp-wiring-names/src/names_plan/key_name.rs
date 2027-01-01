//! Planning the error on a name that is the key of a wiring entry.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{CanNameItem, HasDefIdType, HasSpanType};
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    CanFindOtherEntry, CanListComponents, CanReadScope, CanRecognizeStatementKey, Component,
    ComponentMeant, HasComponentType, HasNamesPlanType, HasNamesPlannerType, KeyNamesNoComponent,
    MeantComponent, MisspelledKey, NameAction, NamesPlanner, OtherEntry, PlanComponentNamed,
    PlanShortName, SIMILAR_COMPONENT_MESSAGE, SimilarNameFix, UnresolvedWiringName,
};

/// The action for a name that is the key of the wiring entry `impl_did`, at `span`. In a `type`
/// statement, [a short name that it means](PlanShortName::plan_short_name) decides first. Otherwise
/// [the component that it means](ComponentMeant::component_meant) does. One of the key's own name
/// needs an import, or is private in its crate. One of a consumer trait is named, and so is one
/// with a similar name, as an edit where the component is in scope and no other entry of the same
/// type has its key. `None` when the key means no component, when several have its name, and when
/// [the one that has it](PlanComponentNamed::plan_component_named) is left.
#[cgp_fn]
#[uses(
    CanFindOtherEntry,
    CanListComponents,
    CanNameItem,
    CanReadScope,
    CanRecognizeStatementKey,
    ComponentMeant,
    SimilarNameFix,
    PlanComponentNamed,
    PlanShortName
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasComponentType.{open Component},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open NameAction},
)]
pub fn plan_key_name(
    &self,
    planner: &mut NamesPlanner,
    name: &str,
    impl_did: DefId,
    span: Span,
) -> Option<NameAction> {
    if self.is_statement_key(impl_did, span)
        && let Some(action) = self.plan_short_name(planner, name, impl_did, span)
    {
        return Some(action);
    }
    let meant = self.component_meant(planner, name)?;
    match meant {
        MeantComponent::Named(_) => self.plan_component_named(planner, name, impl_did, span),
        MeantComponent::OfConsumer {
            consumer,
            component,
        } => Some(NameAction::Reword(
            UnresolvedWiringName::KeyNamesNoComponent(KeyNamesNoComponent {
                key: name.to_owned(),
                consumer,
                component,
            }),
        )),
        MeantComponent::Similar(component) => {
            let components = planner.components.get_or_insert_with(|| self.components());
            let in_scope = components.iter().find(|known| {
                self.item_name(known.marker) == component
                    && self.is_in_scope(known.marker, impl_did)
            });
            // Beside an entry that has the key already, the edit would wire the component twice.
            let fix: Option<Suggestion> = in_scope
                .filter(|known| self.other_entry(impl_did, known.marker) != OtherEntry::ForSame)
                .and_then(|_| self.similar_name_fix(SIMILAR_COMPONENT_MESSAGE, &component, span));
            let mistake = UnresolvedWiringName::MisspelledKey(MisspelledKey {
                key: name.to_owned(),
                component,
            });
            Some(Self::new_name_action(mistake, fix))
        }
    }
}
