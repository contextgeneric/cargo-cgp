//! Tests for the [`ClassPlan`] of the classes that may lack a note or a help.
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
//! Relies on: the wording tests of these classes, which pin the text itself.

use cargo_cgp_error_processing::{
    LogFieldForm, LogFieldNotLogValue, MissingUseProvider, UndeclaredTrait,
};
use cargo_cgp_plan::ClassPlan;

use super::support::plan_class;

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
