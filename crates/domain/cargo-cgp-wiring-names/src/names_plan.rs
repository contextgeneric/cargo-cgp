//! Planning what to do with the name-resolution errors of the wiring entries and `#[cgp_impl]`
//! headers.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{CanFindImportPath, CanNameItem, HasDefIdType, HasSpanType};
use cargo_cgp_item_names::{CAN_USE_COMPONENT_TRAIT, COMPONENT_MARKER_SUFFIX};
use cargo_cgp_similar::similar_name;
use cargo_cgp_stage::{HasReshapeType, Suggestion, UnprovableContext, UnprovableRequirement};
use cgp::prelude::*;

use crate::{
    CanFindKeyedConsumer, CanFindNamedDefinitions, CanFindOtherEntry, CanFindProviderHeader,
    CanListComponents, CanListNameSlots, CanListParamNames, CanListProviderNames,
    CanNameComponentOfConsumer, CanPrintRequirement, CanReadScope, CanReadWrittenKey,
    CgpImplProviderNotDeclared, Component, ComponentNotImported, DerivedComponentFix, EntryKey,
    HasComponentType, HasNameSlotType, HasProviderHeaderType, HeaderComponentMistake, ImportFix,
    KeyNamesNoComponent, MisspelledKey, NameSlot, NameSlotAt, OtherEntry, PathTypeNotDeclared,
    PrivateComponent, ProviderHeader, ProviderNotDeclared, SimilarComponentFix,
    UnresolvedWiringName,
};

/// A name that does not resolve, and what to do with the error on it, over the context's types.
#[cgp_module(HasNamesPlanType)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion})]
pub mod names_plan_types {
    use super::{
        Claim, HasReshapeType, HasSpanType, Suggestion, UnprovableRequirement, UnresolvedWiringName,
    };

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
        /// The requirements (`Person: CanGreet`) that a wiring entry leaves unprovable when its key
        /// or its value does not resolve: a later `E0275` overflow on one is that entry's
        /// consequence.
        pub overflow_requirements: Vec<UnprovableRequirement>,
    }
}

/// The component that a key means which names nothing in scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeantComponent {
    /// One of the key's own name, which the module lacks.
    Named(String),
    /// The component of the one consumer trait whose name the key is with `Component` appended.
    OfConsumer {
        /// The consumer trait.
        consumer: String,
        /// Its component.
        component: String,
    },
    /// The one with the closest name.
    Similar(String),
}

impl MeantComponent {
    /// The name of the component.
    pub fn name(&self) -> &str {
        match self {
            Self::Named(component)
            | Self::OfConsumer { component, .. }
            | Self::Similar(component) => component,
        }
    }
}

/// What the names of one plan share, over the context's types.
#[cgp_module(HasNamesPlannerType)]
#[use_type(HasComponentType.{open Component})]
pub mod names_planner_types {
    use super::{Component, HasComponentType, UnprovableRequirement};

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
        pub overflow_requirements: Vec<UnprovableRequirement>,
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
/// written in a wiring entry is the reader's own. Within them, a repeat of an earlier diagnostic at
/// the same span is dropped, a wiring value naming the provider a `#[cgp_impl]` header also fails
/// to declare is dropped as that header's consequence, and a name no rule explains gets `None`. A
/// type inside an `@`-path of a key or value is a component that needs an import, one that its
/// crate does not export, or a type never declared, and a later one of the same name is dropped as
/// a repeat. A value, a `#[cgp_impl]` provider, or a path type that names a type declared elsewhere
/// was not imported, so it gets `None`, and so does a key that is only close to a component's name.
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

/// Records what each entry with the name of `candidate` leaves unprovable, once, whatever becomes
/// of the error on the name, since the name resolves to nothing either way. An entry without a
/// value leaves its key's component unprovable, and one without a key the component that the key
/// means.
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
    ComponentMeant,
    UnprovableRequirements
)]
#[use_type(
    HasDefIdType.DefId,
    HasNameSlotType.{open NameSlot, open EntryKey},
    HasComponentType.{open Component},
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
                let Some(meant) = self.component_meant(planner, &candidate.name) else {
                    continue;
                };
                let components = planner.components.get_or_insert_with(|| self.components());
                let markers = components
                    .iter()
                    .map(|component| component.marker)
                    .filter(|&marker| self.item_name(marker) == meant.name())
                    .filter(|&marker| self.other_entry(impl_did, marker) != OtherEntry::ForSame);
                (impl_did, markers.collect())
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

/// The component that the key `name` means: one of that name, or else the one of the consumer trait
/// that the name was guessed from, or else the one with the closest name.
///
/// `None` when several consumer traits explain the name, and when no component is close to it. A
/// name close to a component's is also passed when a type of that name is declared where the crate
/// could import it, since the key then lacks an import.
#[cgp_fn]
#[uses(
    CanListComponents,
    CanNameItem,
    CanFindNamedDefinitions,
    CanNameComponentOfConsumer,
    IsNameDeclared
)]
#[use_type(
    HasDefIdType.DefId,
    HasComponentType.{open Component},
    HasNamesPlannerType.{open NamesPlanner},
)]
pub fn component_meant(&self, planner: &mut NamesPlanner, name: &str) -> Option<MeantComponent> {
    let components = planner.components.get_or_insert_with(|| self.components());
    let names: Vec<String> = components
        .iter()
        .map(|component| self.item_name(component.marker))
        .collect();
    if names.iter().any(|known| known == name) {
        return Some(MeantComponent::Named(name.to_owned()));
    }
    if let Some(consumer) = name.strip_suffix(COMPONENT_MARKER_SUFFIX) {
        match self.consumer_traits_named(consumer)[..] {
            [] => {}
            [consumer_did] => {
                return Some(MeantComponent::OfConsumer {
                    consumer: consumer.to_owned(),
                    component: self.component_of_consumer(consumer_did)?,
                });
            }
            _ => return None,
        }
    }
    let similar = similar_name(name, names.iter().map(String::as_str))?;
    (!self.is_name_declared(planner, name)).then(|| MeantComponent::Similar(similar.to_owned()))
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
        UnresolvedWiringName::DerivedComponentName(_) => {
            self.derived_component_fix(&header, *span, false)
        }
        UnresolvedWiringName::ComponentNotImported(name) => {
            self.import_fix(header.impl_did, header.marker, name, *span)
        }
        _ => None,
    };
    Some(Claim::Take(Self::new_name_action(mistake, fix)))
}

/// The action for a name that is the key of the wiring entry `impl_did`, at `span`, by [the
/// component that it means](ComponentMeant::component_meant). One of the key's own name needs an
/// import, or is private in its crate. One of a consumer trait is named, and so is one with a
/// similar name, as an edit where the component is in scope. `None` when the key means no
/// component, when several have its name, and when [the one that has
/// it](PlanComponentNamed::plan_component_named) is left.
#[cgp_fn]
#[uses(
    CanListComponents,
    CanNameItem,
    CanReadScope,
    ComponentMeant,
    SimilarComponentFix,
    PlanComponentNamed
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
            let in_scope = components.iter().any(|known| {
                self.item_name(known.marker) == component
                    && self.is_in_scope(known.marker, impl_did)
            });
            let fix: Option<Suggestion> = in_scope
                .then(|| self.similar_component_fix(&component, span))
                .flatten();
            let mistake = UnresolvedWiringName::MisspelledKey(MisspelledKey {
                key: name.to_owned(),
                component,
            });
            Some(Self::new_name_action(mistake, fix))
        }
    }
}

/// The report on the one component named `name`, for a name in the wiring entry `impl_did`, at
/// `span`: it needs an import, or its crate does not export it. `None` when no component or several
/// have the name, and when the one is exported without an import path.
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
    let Some(path) = self.import_path(marker) else {
        let traits = [Some(provider_trait), self.consumer_trait_keyed_by(marker)];
        let exported = |trait_did: &DefId| self.import_path(*trait_did).is_some();
        let trait_did = traits.into_iter().flatten().find(exported)?;
        let private = self.private_component(marker, trait_did)?;
        let mistake = UnresolvedWiringName::ComponentPrivate(private);
        return (!self.is_name_declared(planner, name)).then_some(NameAction::Reword(mistake));
    };
    let not_imported = ComponentNotImported {
        component: name.to_owned(),
        path,
    };
    let fix: Option<Suggestion> = self.import_fix(impl_did, marker, &not_imported, span);
    let mistake = UnresolvedWiringName::ComponentNotImported(not_imported);
    Some(Self::new_name_action(mistake, fix))
}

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
