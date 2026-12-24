//! Planning what to do with the name-resolution errors of the wiring entries and `#[cgp_impl]`
//! headers.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanFindImportPath, CanNameItem, CanReadSourceText, HasDefIdType, HasSpanType,
};
use cargo_cgp_item_names::{CAN_USE_COMPONENT_TRAIT, COMPONENT_MARKER_SUFFIX};
use cargo_cgp_similar::similar_name;
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    CanFindKeyedConsumer, CanFindNamedDefinitions, CanFindProviderHeader, CanListComponents,
    CanListProviderNames, CanNameComponentOfConsumer, CanPrintRequirement,
    CgpImplProviderNotDeclared, Component, ComponentNotImported, DerivedComponentFix, EntryKey,
    HasComponentType, HasNameSlotType, HasProviderHeaderType, HeaderComponentMistake, ImportFix,
    KeyNamesNoComponent, NameSlot, NameSlotAt, PathTypeNotDeclared, ProviderHeader,
    ProviderNotDeclared, UnresolvedWiringName,
};

/// A name that does not resolve, and what to do with the error on it, over the context's types.
#[cgp_module(HasNamesPlanType)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion})]
pub mod names_plan_types {
    use super::{Claim, HasReshapeType, HasSpanType, Suggestion, UnresolvedWiringName};

    /// One name-resolution `E0425` "cannot find type `name`".
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UnresolvedNameCandidate {
        /// The diagnostic's primary span, the name as written.
        pub span: Span,
        /// The name rustc cannot find.
        pub name: String,
        /// The module that rustc says lacks it, for a qualified path.
        pub module: Option<String>,
    }

    /// How to reword a diagnostic about a name that does not resolve.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum NameAction {
        /// Reword it into the coded form of this mistake.
        Reword(UnresolvedWiringName),
        /// Reword it into the coded form of this mistake, with its help given as a fix: the import
        /// of a component not in scope, or the component named in a provider header's attribute.
        Fix(UnresolvedWiringName, Suggestion),
        /// Reword only its header into the coded form of this mistake, keeping the compiler's own
        /// notes and suggestions, which are right for the mistake except for a type parameter to
        /// add.
        RewordHeader(UnresolvedWiringName),
    }

    /// The action that rewords a diagnostic into `mistake`, with `fix` in place of its help, or
    /// with its help when there is no fix.
    pub fn new_name_action(mistake: UnresolvedWiringName, fix: Option<Suggestion>) -> NameAction {
        match fix {
            Some(fix) => NameAction::Fix(mistake, fix),
            None => NameAction::Reword(mistake),
        }
    }

    /// What to do with the name-resolution diagnostics of the wiring entries, and the overflows to
    /// expect from them.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UnresolvedNamesPlan {
        /// The action for each diagnostic, in the order given. A `Claim::Drop` is a repeat of a
        /// diagnostic at the same span, or the consequence of another's mistake.
        pub actions: Vec<Option<Claim<NameAction>>>,
        /// The requirements (`Person: CanGreet`) a wiring entry whose value does not resolve leaves
        /// unprovable, as the compiler prints them: a later `E0275` overflow on one is that entry's
        /// consequence.
        pub overflow_requirements: Vec<String>,
    }
}

/// What the names of one plan share, over the context's types.
#[cgp_module(HasNamesPlannerType)]
#[use_type(HasComponentType.{open Component})]
pub mod names_planner_types {
    use super::{Component, HasComponentType};

    /// The answers that several names need, each asked once, and what the plan has seen so far.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NamesPlanner {
        /// The providers of `#[cgp_impl]` headers that are declared nowhere.
        pub undeclared_in_cgp_impl: Vec<String>,
        /// Whether a type of each name asked about is declared.
        pub declared: Vec<(String, bool)>,
        /// The components of the program, once a name needed them.
        pub components: Option<Vec<Component>>,
        /// The requirements that the entries leave unprovable.
        pub overflow_requirements: Vec<String>,
        /// The types in paths that are reported.
        pub reported_in_paths: Vec<String>,
    }

    /// The planner of a plan that has seen nothing.
    pub fn new_names_planner() -> NamesPlanner {
        NamesPlanner {
            undeclared_in_cgp_impl: Vec::new(),
            declared: Vec::new(),
            components: None,
            overflow_requirements: Vec::new(),
            reported_in_paths: Vec::new(),
        }
    }
}

/// The action for each name-resolution `E0425` "cannot find type `name`", in the order given. A
/// name outside a wiring entry, a `#[cgp_impl]` header's provider, or a provider header's derived
/// component gets `None` and stays as the compiler wrote it, repeats included. A provider header's
/// derived component is one not imported, not re-exported by the module the header names, or not
/// the trait's component at all. Only that position takes the ``in module`` form, since a path
/// written in a wiring entry is the reader's own. Within them, a repeat of an earlier
/// diagnostic at the same span is dropped, a wiring value naming the provider a `#[cgp_impl]`
/// header also fails to declare is dropped as that header's consequence, and a name no rule
/// explains gets `None`. A type inside an `@`-path of a key or value is a component that needs an
/// import or a type never declared, and a later one of the same name is dropped as a repeat. A
/// value, a `#[cgp_impl]` provider, or a path type that names a type declared elsewhere was not
/// imported, so it gets `None`.
#[cgp_fn]
#[uses(
    NameSlotAt,
    IsNameDeclared,
    RepeatsEarlierName,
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

/// Whether a type of `name` is declared where the crate could import it from, asked once for each
/// name and remembered in `planner`.
#[cgp_fn]
#[uses(CanFindNamedDefinitions)]
#[use_type(HasNamesPlannerType.{open NamesPlanner})]
pub fn is_name_declared(&self, planner: &mut NamesPlanner, name: &str) -> bool {
    if let Some((_, declared)) = planner.declared.iter().find(|(known, _)| known == name) {
        return *declared;
    }
    let declared = self.is_type_declared(name);
    planner.declared.push((name.to_owned(), declared));
    declared
}

/// The action for a name in no wiring entry: the component that a provider header derives, or
/// `None` when no such header is there.
#[cgp_fn]
#[uses(
    CanFindProviderHeader,
    HeaderComponentMistake,
    DerivedComponentFix,
    ImportFix
)]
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
        UnresolvedWiringName::DerivedComponentName(_) => self.derived_component_fix(&header, *span),
        UnresolvedWiringName::ComponentNotImported(name) => {
            self.import_fix(header.impl_did, header.marker, name, *span)
        }
        _ => None,
    };
    Some(Claim::Take(Self::new_name_action(mistake, fix)))
}

/// The action for a name that is the key of the wiring entry `impl_did`, at `span`: the one
/// component of that name elsewhere, which needs an import, or, when the name is a consumer trait's
/// with `Component` appended, that trait's component, named differently. `None` when several
/// components or consumer traits have the name, when none has, and when the one component has no
/// import path.
#[cgp_fn]
#[uses(
    CanListComponents,
    CanNameItem,
    CanFindNamedDefinitions,
    CanNameComponentOfConsumer,
    PlanMissingImport
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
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
    let components = planner.components.get_or_insert_with(|| self.components());
    if components
        .iter()
        .any(|component| self.item_name(component.marker) == name)
    {
        return self.plan_missing_import(components, name, impl_did, span);
    }
    let consumer = name.strip_suffix(COMPONENT_MARKER_SUFFIX)?;
    let [consumer_did] = self.consumer_traits_named(consumer)[..] else {
        return None;
    };
    Some(NameAction::Reword(
        UnresolvedWiringName::KeyNamesNoComponent(KeyNamesNoComponent {
            key: name.to_owned(),
            consumer: consumer.to_owned(),
            component: self.component_of_consumer(consumer_did)?,
        }),
    ))
}

/// The import of the component named `name`, for a name in the wiring entry `impl_did`, at `span`.
/// `None` when no component or several have the name, or when the one has no import path.
#[cgp_fn]
#[uses(CanNameItem, CanFindImportPath, ImportFix)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasComponentType.{open Component},
    HasNamesPlanType.{open NameAction},
)]
pub fn plan_missing_import(
    &self,
    components: &[Component],
    name: &str,
    impl_did: DefId,
    span: Span,
) -> Option<NameAction> {
    let mut named = components
        .iter()
        .filter(|component| self.item_name(component.marker) == name);
    let marker = named.next()?.marker;
    if named.next().is_some() {
        return None;
    }
    let not_imported = ComponentNotImported {
        component: name.to_owned(),
        path: self.import_path(marker)?,
    };
    let fix: Option<Suggestion> = self.import_fix(impl_did, marker, &not_imported, span);
    let mistake = UnresolvedWiringName::ComponentNotImported(not_imported);
    Some(Self::new_name_action(mistake, fix))
}

/// The action for a name that is the value of the wiring entry `impl_did`, whose key is `key`.
///
/// Postcondition: the requirements that the entry leaves unprovable are recorded first, whatever
/// the action is, since the value resolves to nothing either way.
#[cgp_fn]
#[uses(
    UnprovableRequirements,
    IsNameDeclared,
    CanListComponents,
    CanReadSourceText,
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
    planner
        .overflow_requirements
        .extend(self.unprovable_requirements(key, impl_did));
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
    let key_text = self.source_text(key.span)?;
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
            key: key_text,
            near_miss,
        }),
    )))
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

/// The action for a name at `span` inside an `@`-path, whose place is `slot`. A name that a path
/// reported already is dropped, in whichever entry and wherever in the path it is.
///
/// Precondition: `slot` is a place inside a path. Any other gives `None`.
#[cgp_fn]
#[uses(
    UnprovableRequirements,
    IsNameDeclared,
    CanListComponents,
    PlanMissingImport
)]
#[use_type(
    HasSpanType.Span,
    HasNameSlotType.{open NameSlot, open EntryKey},
    HasComponentType.{open Component},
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
        key,
        impl_did,
        in_value,
        whole_segment,
    } = slot
    else {
        return None;
    };
    if *in_value {
        planner
            .overflow_requirements
            .extend(self.unprovable_requirements(key, *impl_did));
    }
    if planner.reported_in_paths.iter().any(|known| known == name) {
        return Some(Claim::Drop);
    }
    if *whole_segment {
        let components = planner.components.get_or_insert_with(|| self.components());
        if let Some(action) = self.plan_missing_import(components, name, *impl_did, span) {
            planner.reported_in_paths.push(name.to_owned());
            return Some(Claim::Take(action));
        }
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

/// The requirements a wiring entry with an unresolved value leaves unprovable, as the compiler
/// prints them up to the component's parameters: the entry's context implementing the consumer
/// trait of the component its key names (`Person: CanGreet`, what a call reports), and using the
/// component (`Person: CanUseComponent<GreeterComponent`, what a check reports, closed by `>` or
/// followed by the parameters it checks). None for a key that names no component.
#[cgp_fn]
#[uses(CanFindKeyedConsumer, CanPrintRequirement)]
#[use_type(HasDefIdType.DefId, HasNameSlotType.{open EntryKey})]
pub fn unprovable_requirements(&self, key: &EntryKey, impl_did: DefId) -> Vec<String> {
    let Some(marker) = key.item else {
        return Vec::new();
    };
    let Some(consumer) = self.consumer_trait_keyed_by(marker) else {
        return Vec::new();
    };
    let context = self.print_self_type(impl_did);
    let consumer = self.print_item(consumer);
    let marker = self.print_item(marker);
    vec![
        format!("{context}: {consumer}"),
        format!("{context}: {CAN_USE_COMPONENT_TRAIT}<{marker}"),
    ]
}
