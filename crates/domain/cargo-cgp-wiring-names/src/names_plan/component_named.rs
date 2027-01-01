//! Planning the error on a name that is the one of a component, in a key or in a path.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{CanFindImportPath, CanNameItem, HasDefIdType, HasSpanType};
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    COMPONENT_IMPORT_FIX_MESSAGE, CanFindKeyedConsumer, CanListComponents, Component,
    ComponentNotImported, HasComponentType, HasNamesPlanType, HasNamesPlannerType, ImportFix,
    IsNameDeclared, NameAction, NamesPlanner, PrivateComponent, UnresolvedWiringName,
};

/// The report on the one component named `name`, for a name in the wiring entry `impl_did`, at
/// `span`: it needs an import, or its crate does not export it. `None` when no component or several
/// have the name, and when the one is exported without an import path, or is one of this crate
/// whose declaration the entry cannot name. `rustc`'s error then stays, which knows the re-exports.
///
/// A private one is also passed when its crate exports neither of its traits, since the program
/// then means no component that it could know. And it is passed when a type of that name is
/// declared where the crate could import it, since the name can stand for that type.
#[cgp_fn]
#[uses(
    CanListComponents,
    CanNameItem,
    CanFindImportPath,
    CanFindKeyedConsumer,
    ImportFix,
    IsNameDeclared,
    PrivateComponent
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasComponentType.{open Component},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open NameAction},
)]
pub fn plan_component_named(
    &self,
    planner: &mut NamesPlanner,
    name: &str,
    impl_did: DefId,
    span: Span,
) -> Option<NameAction> {
    let components = planner.components.get_or_insert_with(|| self.components());
    let mut named = components
        .iter()
        .filter(|component| self.item_name(component.marker) == name);
    let (marker, provider_trait) = named.next().map(|one| (one.marker, one.provider_trait))?;
    if named.next().is_some() {
        return None;
    }
    let Some(path) = self.import_path(marker, Some(impl_did)) else {
        let traits = [Some(provider_trait), self.consumer_trait_keyed_by(marker)];
        let exported = |trait_did: &DefId| self.import_path(*trait_did, Some(impl_did)).is_some();
        let trait_did = traits.into_iter().flatten().find(exported)?;
        let private = self.private_component(marker, trait_did)?;
        let mistake = UnresolvedWiringName::ComponentPrivate(private);
        return (!self.is_name_declared(planner, name)).then_some(NameAction::Reword(mistake));
    };
    let message = COMPONENT_IMPORT_FIX_MESSAGE;
    let fix: Option<Suggestion> = self.import_fix(impl_did, marker, &path, message, span);
    let mistake = UnresolvedWiringName::ComponentNotImported(ComponentNotImported {
        component: name.to_owned(),
        path,
    });
    Some(Self::new_name_action(mistake, fix))
}
