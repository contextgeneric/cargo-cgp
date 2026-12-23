//! One plan value for each class the emitter reshapes before the typed resolver.
//!
//! Each such class words its diagnostic through a header function and, for most, help and note
//! functions with their own return shapes (a `String`, an `Option`, or a `Vec`). A [`ClassPlan`]
//! gathers one class's wording into one value, so the emitter writes every reshape the same way.
//! Each constructor only composes the class's existing wording functions, which own the text and
//! its tests. The typed resolver's wording keeps its own [`DiagnosisPlan`](crate::DiagnosisPlan),
//! since its note is rendered at the flush rather than when the diagnostic arrives.

use cgp::prelude::*;

use crate::diagnosis::span_policy::SpanPolicy;
use crate::diagnosis::{
    AutoDispatchOverlap, BodyMistake, CgpImplMisuse, CheckMistake, CompositeStepOutOfOrder,
    EntryMistake, GetterReturnsNonCopy, MissingUseProvider, OrphanConflict,
    ProviderImplWithoutMacro, ProviderTraitInUses, UndeclaredRequirement, UndeclaredTrait,
    UnimportedAbstractType, UnresolvedWiringName, WiringConflict, auto_dispatch_overlap_help,
    auto_dispatch_overlap_note, cgp_impl_provider_not_declared_help, check_at_unit_parameters_help,
    component_not_imported_help, component_not_in_module_help, component_not_in_module_note,
    composite_step_out_of_order_help, consumer_trait_as_key_help,
    consumer_trait_in_provider_bound_help, consumer_trait_in_provider_impl_help,
    derived_component_name_help, derived_component_name_note, duplicate_check_help,
    duplicate_check_trait_help, entry_parameters_not_in_key_help, generic_default_impl_help,
    getter_returns_non_copy_helps, key_names_no_component_help, log_field_not_log_value_help,
    loop_key_without_variable_help, missing_use_provider_help, non_cgp_trait_in_cgp_impl_help,
    orphan_conflict_help, path_type_not_declared_help, plan_auto_dispatch_overlap,
    plan_cgp_impl_provider_not_declared, plan_check_at_unit_parameters,
    plan_component_not_imported, plan_component_not_in_module, plan_composite_step_out_of_order,
    plan_consumer_trait_as_key, plan_consumer_trait_in_provider_bound,
    plan_consumer_trait_in_provider_impl, plan_derived_component_name, plan_duplicate_check,
    plan_duplicate_check_trait, plan_duplicate_redirect, plan_duplicate_wiring,
    plan_entry_parameters_not_in_key, plan_generic_default_impl, plan_getter_returns_non_copy,
    plan_key_names_no_component, plan_log_field_not_log_value, plan_loop_key_without_variable,
    plan_missing_use_provider, plan_multiple_namespaces, plan_non_cgp_trait_in_cgp_impl,
    plan_orphan_conflict, plan_overlapping_wiring, plan_path_type_not_declared,
    plan_provider_impl_without_macro, plan_provider_not_declared, plan_provider_trait_in_uses,
    plan_question_mark_on_foreign_error, plan_redirect_collision, plan_undeclared_requirement,
    plan_undeclared_trait, plan_unimported_abstract_type, plan_untyped_raise,
    plan_wrap_foreign_error, provider_impl_without_macro_help, provider_not_declared_help,
    provider_trait_in_uses_help, question_mark_on_foreign_error_help, redirect_collision_help,
    undeclared_requirement_helps, undeclared_trait_help, unimported_abstract_type_help,
    untyped_raise_help, wrap_foreign_error_help,
};

/// The wording of one reshaped diagnostic: the coded header that replaces rustc's message, the
/// notes that say why the program fails, and the `help`s that name the fix. A class with no note,
/// or with no fix it can state, leaves that list empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassPlan {
    /// The coded header that replaces rustc's message.
    pub header: String,
    /// The notes that say why the program fails, in order.
    pub notes: Vec<String>,
    /// The `help`s that name the fix, in order.
    pub helps: Vec<String>,
}

impl ClassPlan {
    /// A duplicate-key wiring conflict (`[CGP-E010]` to `[CGP-E014]`); only a redirect collision
    /// that names its provider has a help.
    pub fn wiring_conflict(conflict: &WiringConflict) -> Self {
        let (header, help) = match conflict {
            WiringConflict::DuplicateWiring(conflict) => (plan_duplicate_wiring(conflict), None),
            WiringConflict::OverlappingWiring(conflict) => {
                (plan_overlapping_wiring(conflict), None)
            }
            WiringConflict::MultipleNamespaces(conflict) => {
                (plan_multiple_namespaces(conflict), None)
            }
            WiringConflict::RedirectCollision(conflict) => (
                plan_redirect_collision(conflict),
                redirect_collision_help(conflict),
            ),
            WiringConflict::DuplicateRedirect(conflict) => {
                (plan_duplicate_redirect(conflict), None)
            }
        };
        Self {
            header,
            notes: Vec::new(),
            helps: help.into_iter().collect(),
        }
    }

    /// An orphan-rule namespace registration (`[CGP-E022]`), with its ownership fix.
    pub fn orphan_conflict(conflict: &OrphanConflict) -> Self {
        Self {
            header: plan_orphan_conflict(conflict),
            notes: Vec::new(),
            helps: vec![orphan_conflict_help(conflict)],
        }
    }

    /// An impl beside a `#[cgp_auto_dispatch]` trait's blanket impl (`[CGP-E023]`), with the
    /// reason it overlaps and the fix for its `Self` type.
    pub fn auto_dispatch_overlap(overlap: &AutoDispatchOverlap) -> Self {
        Self {
            header: plan_auto_dispatch_overlap(overlap),
            notes: vec![auto_dispatch_overlap_note(overlap)],
            helps: vec![auto_dispatch_overlap_help(overlap)],
        }
    }

    /// A mistake in a check table (`[CGP-E015]`, `[CGP-E016]`, `[CGP-E060]`), with its fix.
    pub fn check_mistake(mistake: &CheckMistake) -> Self {
        let (header, help) = match mistake {
            CheckMistake::DuplicateCheck(mistake) => {
                (plan_duplicate_check(mistake), duplicate_check_help(mistake))
            }
            CheckMistake::DuplicateCheckTrait(mistake) => (
                plan_duplicate_check_trait(mistake),
                duplicate_check_trait_help(mistake),
            ),
            CheckMistake::CheckAtUnitParameters(mistake) => (
                plan_check_at_unit_parameters(mistake),
                check_at_unit_parameters_help(mistake),
            ),
        };
        Self {
            header,
            notes: Vec::new(),
            helps: vec![help],
        }
    }

    /// A mistake in an entry's generic parameters (`[CGP-E017]` to `[CGP-E019]`), with its fix.
    pub fn entry_mistake(mistake: &EntryMistake) -> Self {
        let (header, help) = match mistake {
            EntryMistake::LoopKeyWithoutVariable(mistake) => (
                plan_loop_key_without_variable(mistake),
                loop_key_without_variable_help(mistake),
            ),
            EntryMistake::GenericDefaultImpl(mistake) => (
                plan_generic_default_impl(mistake),
                generic_default_impl_help(mistake),
            ),
            EntryMistake::EntryParametersNotInKey(mistake) => (
                plan_entry_parameters_not_in_key(mistake),
                entry_parameters_not_in_key_help(mistake),
            ),
        };
        Self {
            header,
            notes: Vec::new(),
            helps: vec![help],
        }
    }

    /// A trait a CGP body uses without declaring it (`[CGP-E030]`); the help is left out when the
    /// bound cannot be written.
    pub fn undeclared_trait(undeclared: &UndeclaredTrait) -> Self {
        Self {
            header: plan_undeclared_trait(undeclared),
            notes: Vec::new(),
            helps: undeclared_trait_help(undeclared).into_iter().collect(),
        }
    }

    /// A `#[cgp_builder]` body that calls a step before the step whose output it runs on
    /// (`[CGP-E072]`), with the help to call that step first.
    pub fn composite_step_out_of_order(out_of_order: &CompositeStepOutOfOrder) -> Self {
        Self {
            header: plan_composite_step_out_of_order(out_of_order),
            notes: Vec::new(),
            helps: vec![composite_step_out_of_order_help(out_of_order)],
        }
    }

    /// A mistake in a body that `#[handle_error]` or `#[handle_log]` rewrites (`[CGP-E080]` to
    /// `[CGP-E083]`), with the help that names its fix, when the tool can state one.
    pub fn body_mistake(mistake: &BodyMistake) -> Self {
        let (header, help) = match mistake {
            BodyMistake::QuestionMarkOnForeignError(mistake) => (
                plan_question_mark_on_foreign_error(mistake),
                Some(question_mark_on_foreign_error_help(mistake)),
            ),
            BodyMistake::UntypedRaise(mistake) => (
                plan_untyped_raise(mistake),
                Some(untyped_raise_help(mistake)),
            ),
            BodyMistake::WrapForeignError(mistake) => (
                plan_wrap_foreign_error(mistake),
                Some(wrap_foreign_error_help(mistake)),
            ),
            BodyMistake::LogFieldNotLogValue(mistake) => (
                plan_log_field_not_log_value(mistake),
                log_field_not_log_value_help(mistake),
            ),
        };
        Self {
            header,
            notes: Vec::new(),
            helps: help.into_iter().collect(),
        }
    }

    /// A getter trait whose owned returns are not `Copy` (`[CGP-E071]`), with a help for each
    /// getter that returns a reference instead.
    pub fn getter_returns_non_copy(mistake: &GetterReturnsNonCopy) -> Self {
        Self {
            header: plan_getter_returns_non_copy(mistake),
            notes: Vec::new(),
            helps: getter_returns_non_copy_helps(mistake),
        }
    }

    /// An inner provider used without `#[use_provider]` (`[CGP-E031]`); the help is left out when
    /// the provider trait cannot be written.
    pub fn missing_use_provider(missing: &MissingUseProvider) -> Self {
        Self {
            header: plan_missing_use_provider(missing),
            notes: Vec::new(),
            helps: missing_use_provider_help(missing).into_iter().collect(),
        }
    }

    /// A `#[cgp_impl]` that names the wrong half of a component (`[CGP-E032]` to `[CGP-E034]`).
    pub fn cgp_impl_misuse(misuse: &CgpImplMisuse) -> Self {
        let (header, help) = match misuse {
            CgpImplMisuse::ConsumerTraitInProviderImpl(misuse) => (
                plan_consumer_trait_in_provider_impl(misuse),
                consumer_trait_in_provider_impl_help(misuse),
            ),
            CgpImplMisuse::NonCgpTraitInCgpImpl(misuse) => (
                plan_non_cgp_trait_in_cgp_impl(misuse),
                non_cgp_trait_in_cgp_impl_help(misuse),
            ),
            CgpImplMisuse::ConsumerTraitInProviderBound(misuse) => (
                plan_consumer_trait_in_provider_bound(misuse),
                consumer_trait_in_provider_bound_help(misuse),
            ),
        };
        Self {
            header,
            notes: Vec::new(),
            helps: vec![help],
        }
    }

    /// A provider trait named in `#[uses]` (`[CGP-E037]`).
    pub fn provider_trait_in_uses(misuse: &ProviderTraitInUses) -> Self {
        Self {
            header: plan_provider_trait_in_uses(misuse),
            notes: Vec::new(),
            helps: vec![provider_trait_in_uses_help(misuse)],
        }
    }

    /// A provider-trait impl written without `#[cgp_provider]` (`[CGP-E039]`).
    pub fn provider_impl_without_macro(mistake: &ProviderImplWithoutMacro) -> Self {
        Self {
            header: plan_provider_impl_without_macro(mistake),
            notes: Vec::new(),
            helps: vec![provider_impl_without_macro_help(mistake)],
        }
    }

    /// An abstract type used without `#[use_type]` (`[CGP-E035]`).
    pub fn unimported_abstract_type(unimported: &UnimportedAbstractType) -> Self {
        Self {
            header: plan_unimported_abstract_type(unimported),
            notes: Vec::new(),
            helps: vec![unimported_abstract_type_help(unimported)],
        }
    }

    /// Requirements a provider does not declare (`[CGP-E036]`), with one help per kind of
    /// declaration they need.
    pub fn undeclared_requirement(undeclared: &UndeclaredRequirement) -> Self {
        Self {
            header: plan_undeclared_requirement(undeclared),
            notes: Vec::new(),
            helps: undeclared_requirement_helps(undeclared),
        }
    }

    /// A wiring name that does not resolve (`[CGP-E038]`, `[CGP-E040]` to `[CGP-E044]`, and
    /// `[CGP-E070]`), with the reason where the header alone does not show it; the help is left out
    /// when the tool knows no fix.
    pub fn unresolved_wiring_name(name: &UnresolvedWiringName) -> Self {
        let (header, note, help) = match name {
            UnresolvedWiringName::ConsumerTraitAsKey(name) => (
                plan_consumer_trait_as_key(name),
                None,
                Some(consumer_trait_as_key_help(name)),
            ),
            UnresolvedWiringName::ComponentNotImported(name) => (
                plan_component_not_imported(name),
                None,
                Some(component_not_imported_help(name)),
            ),
            UnresolvedWiringName::ComponentNotInModule(name) => (
                plan_component_not_in_module(name),
                Some(component_not_in_module_note(name)),
                Some(component_not_in_module_help(name)),
            ),
            UnresolvedWiringName::DerivedComponentName(name) => (
                plan_derived_component_name(name),
                derived_component_name_note(name),
                Some(derived_component_name_help(name)),
            ),
            UnresolvedWiringName::KeyNamesNoComponent(name) => (
                plan_key_names_no_component(name),
                None,
                Some(key_names_no_component_help(name)),
            ),
            UnresolvedWiringName::ProviderNotDeclared(name) => (
                plan_provider_not_declared(name),
                None,
                provider_not_declared_help(name),
            ),
            UnresolvedWiringName::CgpImplProviderNotDeclared(name) => (
                plan_cgp_impl_provider_not_declared(name),
                None,
                Some(cgp_impl_provider_not_declared_help(name)),
            ),
            UnresolvedWiringName::PathTypeNotDeclared(name) => (
                plan_path_type_not_declared(name),
                None,
                path_type_not_declared_help(name),
            ),
        };
        Self {
            header,
            notes: note.into_iter().collect(),
            helps: help.into_iter().collect(),
        }
    }

    /// A wiring name that does not resolve, whose fix is a suggestion beside the plan: no help,
    /// since the suggestion carries the fix the help names.
    pub fn unresolved_wiring_name_beside_fix(name: &UnresolvedWiringName) -> Self {
        Self {
            helps: Vec::new(),
            ..Self::unresolved_wiring_name(name)
        }
    }
}

/// Wording a class of mistake: its plan, and which of rustc's spans stay beside it. A context that
/// wires an enum of classes to [`UseDispatch`](cgp::core::component::UseDispatch) words it as the
/// payload of its variant.
#[cgp_component(ClassPlanner)]
#[derive_dispatch]
pub trait CanPlanClass<Class> {
    /// The header, notes, and `help`s of `class`.
    fn plan_class(&self, #[dispatch] class: &Class) -> ClassPlan;

    /// Which of rustc's spans the report of `class` keeps.
    fn span_policy(&self, #[dispatch] class: &Class) -> SpanPolicy;
}

/// Plans any class as its context does, without the `help`s, for a report whose structured
/// suggestion carries the fix that they name. A caller names this provider in place of the
/// context's own.
#[cgp_impl(new PlanBesideFix)]
#[uses(CanPlanClass<Class>)]
impl<Class> ClassPlanner<Class> {
    fn plan_class(&self, class: &Class) -> ClassPlan {
        ClassPlan {
            helps: Vec::new(),
            ..CanPlanClass::plan_class(self, class)
        }
    }

    fn span_policy(&self, class: &Class) -> SpanPolicy {
        CanPlanClass::span_policy(self, class)
    }
}
