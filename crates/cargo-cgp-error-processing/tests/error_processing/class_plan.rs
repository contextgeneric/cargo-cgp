//! Tests for the [`ClassPlan`] of the classes that may lack a note or a help, and for the plan
//! beside a fix.
//!
//! Each class's planner composes the class's wording functions, whose text the class's own test
//! module pins. Most classes always have the same number of notes and helps. The classes here have
//! a function that may give nothing, so their planners also decide whether the plan holds an entry.
//! The fixtures under `tests/ui/` show the whole report of every class, with the spans that stay.
//!
//! Property: for all models m of a class C here, the header of `plan_class(&m)` starts with C's
//!   code, and `notes` and `helps` hold one entry for each note and fix that the error-code catalog
//!   (`cgp-knowledge-base/cargo-cgp/error-code.md`) says C states for m, each a non-empty sentence
//!   that is not itself a coded header.
//! Relies on: the wording tests of these classes, in `wiring.rs`, `undeclared.rs`,
//!   `cgp_impl_misuse.rs`, `wiring_name.rs`, and `body_mistake.rs`, which pin the text itself.

use cargo_cgp_error_processing::{
    ClassPlan, ClassPlanner, DerivedComponentName, LogFieldForm, LogFieldNotLogValue,
    MissingUseProvider, PathTypeNotDeclared, PlanBesideFix, ProviderNotDeclared, RedirectCollision,
    UndeclaredTrait, UnresolvedWiringName, WiringConflict, WiringKey,
};

use super::support::{LeafCx, plan_class};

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

/// A key wired directly, to `provider` when a reader wrote it, that another entry redirects.
fn redirect(provider: Option<&str>) -> WiringConflict {
    WiringConflict::RedirectCollision(RedirectCollision {
        context: "Shop".to_owned(),
        key: WiringKey::Component("PricerComponent".to_owned()),
        path: "@shop.PricerComponent".to_owned(),
        provider: provider.map(str::to_owned),
        params: Vec::new(),
    })
}

/// An undeclared trait whose bound the tool writes as `bound`.
fn undeclared(bound: Option<&str>) -> UndeclaredTrait {
    UndeclaredTrait {
        trait_name: "CanPrice".to_owned(),
        bound: bound.map(str::to_owned),
        unresolved: Vec::new(),
    }
}

/// An inner provider without its import, whose provider trait the tool writes as `provider_trait`.
fn missing(provider_trait: Option<&str>) -> MissingUseProvider {
    MissingUseProvider {
        inner: "InnerPricer".to_owned(),
        provider_trait: provider_trait.map(str::to_owned),
        unresolved: Vec::new(),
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
        attribute: "#[cgp_impl(new FixedPrice: PriceComponent)]".to_owned(),
        imports_component: true,
    })
}

/// A log field of a concrete type, which implements `Debug` or no formatting trait.
fn log_field(debug: bool) -> LogFieldNotLogValue {
    LogFieldNotLogValue {
        field: "price".to_owned(),
        ty: "Price".to_owned(),
        form: LogFieldForm::Concrete {
            debug,
            display: false,
        },
    }
}

// Property: the module's property, over each case that the catalog gives its own notes or helps.
// Concern: an absent note or fix could show as an empty entry.
// Handled: an optional text is collected from an `Option`, so `None` adds no entry.
#[test]
fn a_class_plan_holds_an_entry_only_for_a_note_or_fix_it_states() {
    for (case, plan, code, notes, helps) in [
        (
            "a redirect collision naming its provider",
            plan_class(&redirect(Some("FixedPrice"))),
            "CGP-E013",
            0,
            1,
        ),
        (
            "a redirect collision naming no provider",
            plan_class(&redirect(None)),
            "CGP-E013",
            0,
            0,
        ),
        (
            "an undeclared trait with a writable bound",
            plan_class(&undeclared(Some("CanPrice"))),
            "CGP-E030",
            0,
            1,
        ),
        (
            "an undeclared trait without a writable bound",
            plan_class(&undeclared(None)),
            "CGP-E030",
            0,
            0,
        ),
        (
            "a missing use_provider with a writable trait",
            plan_class(&missing(Some("Pricer"))),
            "CGP-E031",
            0,
            1,
        ),
        (
            "a missing use_provider without a writable trait",
            plan_class(&missing(None)),
            "CGP-E031",
            0,
            0,
        ),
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
        // The catalog gives `CGP-E083` a help only for a type that a shorthand logs.
        (
            "a log field that a shorthand logs",
            plan_class(&log_field(true)),
            "CGP-E083",
            0,
            1,
        ),
        (
            "a log field that no shorthand logs",
            plan_class(&log_field(false)),
            "CGP-E083",
            0,
            0,
        ),
    ] {
        check_plan(case, &plan, code, notes, helps);
    }
}

// Property: the plan beside a fix is the class's plan without its helps, since the fix carries what
//   the help names. The header and the notes stay.
// Reaches: the name has a note and a help of its own.
#[test]
fn the_plan_beside_a_fix_drops_the_helps_alone() {
    let name = derived_name("P");
    let plan = plan_class(&name);
    assert!(!plan.notes.is_empty() && !plan.helps.is_empty(), "{plan:?}");
    assert_eq!(
        <PlanBesideFix as ClassPlanner<LeafCx, _>>::plan_class(&LeafCx, &name),
        ClassPlan {
            helps: Vec::new(),
            ..plan
        }
    );
}
