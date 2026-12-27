//! Tests for the plan of the classes of this domain that may lack a note or a help.
//!
//! Each class's planner composes the class's wording functions, whose text the modules beside this
//! one pin. These classes have a function that may give nothing, so their planners also decide
//! whether the plan holds an entry.
//!
//! Property: for all models m of a class C here, the header of `plan_class(&m)` starts with C's
//!   code, and `notes` and `helps` hold one entry for each note and fix that the error-code catalog
//!   (`cgp-knowledge-base/cargo-cgp/error-code.md`) says C states for m, each a non-empty sentence
//!   that is not itself a coded header.
//! Relies on: the wording tests of these classes, which pin the text itself.

use cargo_cgp_plan::{CanPlanClass, ClassPlan, ClassPlannerComponent};
use cargo_cgp_wiring_names::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule, ComponentPrivate,
    ConsumerTraitAsKey, DerivedComponentName, KeyNamesNoComponent, MisspelledKey,
    PathTypeNotDeclared, PlanCgpImplProviderNotDeclared, PlanComponentNotImported,
    PlanComponentNotInModule, PlanComponentPrivate, PlanConsumerTraitAsKey,
    PlanDerivedComponentName, PlanKeyNamesNoComponent, PlanMisspelledKey, PlanPathTypeNotDeclared,
    PlanProviderNotDeclared, ProviderNotDeclared, UnresolvedWiringName,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// A context that plans the classes of this domain, each through its shipped provider.
struct DomainCx;

delegate_components! {
    DomainCx {
        open { ClassPlannerComponent };

        @ClassPlannerComponent.ConsumerTraitAsKey: PlanConsumerTraitAsKey,
        @ClassPlannerComponent.ComponentNotImported: PlanComponentNotImported,
        @ClassPlannerComponent.ComponentNotInModule: PlanComponentNotInModule,
        @ClassPlannerComponent.ComponentPrivate: PlanComponentPrivate,
        @ClassPlannerComponent.DerivedComponentName: PlanDerivedComponentName,
        @ClassPlannerComponent.KeyNamesNoComponent: PlanKeyNamesNoComponent,
        @ClassPlannerComponent.MisspelledKey: PlanMisspelledKey,
        @ClassPlannerComponent.ProviderNotDeclared: PlanProviderNotDeclared,
        @ClassPlannerComponent.CgpImplProviderNotDeclared: PlanCgpImplProviderNotDeclared,
        @ClassPlannerComponent.PathTypeNotDeclared: PlanPathTypeNotDeclared,
        @ClassPlannerComponent.UnresolvedWiringName: UseDispatch,
    }
}

/// The plan of `class`.
fn plan_class<Class>(class: &Class) -> ClassPlan
where
    DomainCx: CanPlanClass<Class>,
{
    DomainCx.plan_class(class)
}

/// Check `plan`, the row named `case`, against the property above: its header carries `code`, and
/// it holds `notes` notes and `helps` helps, none empty and none a coded header.
fn check_plan(case: &str, plan: &ClassPlan, code: &str, notes: usize, helps: usize) {
    assert!(
        plan.header.starts_with(&format!("[{code}] ")),
        "{case}: the header carries the class code {code}: {:?}",
        plan.header,
    );
    assert_eq!(
        plan.notes.len(),
        notes,
        "{case}: the class's notes: {:?}",
        plan.notes
    );
    assert_eq!(
        plan.helps.len(),
        helps,
        "{case}: the class's helps: {:?}",
        plan.helps
    );
    for text in plan.notes.iter().chain(&plan.helps) {
        assert!(
            !text.is_empty() && !text.starts_with("[CGP-"),
            "{case}: a note or help is a sentence of its own, not a header: {text:?}",
        );
    }
}

/// A wired provider that is not declared, beside a provider with a similar name.
fn undeclared_value(near_miss: Option<&str>) -> UnresolvedWiringName {
    UnresolvedWiringName::ProviderNotDeclared(ProviderNotDeclared {
        provider: "FixedPrise".to_owned(),
        key: "PricerComponent".to_owned(),
        near_miss: near_miss.map(str::to_owned),
    })
}

/// An undeclared type in a wiring path, as a whole segment or nested in one.
fn path_type(whole_segment: bool) -> UnresolvedWiringName {
    UnresolvedWiringName::PathTypeNotDeclared(PathTypeNotDeclared {
        name: "Money".to_owned(),
        whole_segment,
    })
}

/// A header that names the provider trait `Pricer` as `written`, in a module that imports the
/// trait's component.
fn derived_name(written: &str) -> UnresolvedWiringName {
    UnresolvedWiringName::DerivedComponentName(DerivedComponentName {
        derived: format!("{written}Component"),
        written: written.to_owned(),
        provider_trait: "Pricer".to_owned(),
        component: "PriceComponent".to_owned(),
        attribute: Some("#[cgp_impl(new FixedPrice: PriceComponent)]".to_owned()),
        imports_component: true,
    })
}

// Property: the module's property, over each case that the catalog gives its own notes or helps.
// Concern: an absent note or fix could show as an empty entry.
// Handled: an optional text is collected from an `Option`, so `None` adds no entry.
#[test]
fn a_class_plan_holds_an_entry_only_for_a_note_or_fix_it_states() {
    for (case, plan, code, notes, helps) in [
        // The catalog gives `CGP-E043` a help only for a near miss.
        (
            "an undeclared provider without a near miss",
            plan_class(&undeclared_value(None)),
            "CGP-E043",
            0,
            0,
        ),
        (
            "an undeclared provider with a near miss",
            plan_class(&undeclared_value(Some("FixedPrice"))),
            "CGP-E043",
            0,
            1,
        ),
        // The catalog gives `CGP-E044` a help only for a whole segment of the path.
        (
            "a type nested in a path segment",
            plan_class(&path_type(false)),
            "CGP-E044",
            0,
            0,
        ),
        (
            "a type that is a whole path segment",
            plan_class(&path_type(true)),
            "CGP-E044",
            0,
            1,
        ),
        // The catalog gives `CGP-E042` a help for each of its two forms.
        (
            "a misspelled key",
            plan_class(&UnresolvedWiringName::MisspelledKey(MisspelledKey {
                key: "PricerComponet".to_owned(),
                component: "PricerComponent".to_owned(),
            })),
            "CGP-E042",
            0,
            1,
        ),
        // The catalog gives `CGP-E070` a note only when the trait is imported under another name.
        (
            "a derived name of a trait imported under another name",
            plan_class(&derived_name("P")),
            "CGP-E070",
            1,
            1,
        ),
        (
            "a derived name of a component with a key of its own",
            plan_class(&derived_name("Pricer")),
            "CGP-E070",
            0,
            1,
        ),
    ] {
        check_plan(case, &plan, code, notes, helps);
    }
}
