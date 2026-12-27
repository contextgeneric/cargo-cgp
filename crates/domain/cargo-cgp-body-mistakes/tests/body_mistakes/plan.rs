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

use cargo_cgp_body_mistakes::{LogFieldForm, LogFieldNotLogValue, PlanLogFieldNotLogValue};
use cargo_cgp_plan::{CanPlanClass, ClassPlan, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that plans the classes of this domain, each through its shipped provider.
struct DomainCx;

delegate_components! {
    DomainCx {
        open { ClassPlannerComponent };

        @ClassPlannerComponent.LogFieldNotLogValue: PlanLogFieldNotLogValue,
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

/// A log field of a concrete type, which implements `Debug` or no formatting trait.
fn log_field(debug: bool) -> LogFieldNotLogValue {
    LogFieldNotLogValue {
        field: "price".to_owned(),
        other_fields: Vec::new(),
        ty: "Price".to_owned(),
        form: LogFieldForm::Concrete {
            debug,
            display: false,
        },
        keys_are_variables: true,
    }
}

// Property: the module's property, over each case that the catalog gives its own notes or helps.
// Concern: an absent note or fix could show as an empty entry.
// Handled: an optional text is collected from an `Option`, so `None` adds no entry.
#[test]
fn a_class_plan_holds_an_entry_only_for_a_note_or_fix_it_states() {
    for (case, plan, code, notes, helps) in [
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
