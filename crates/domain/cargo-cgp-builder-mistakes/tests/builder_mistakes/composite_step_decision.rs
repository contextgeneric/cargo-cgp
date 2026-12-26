//! Tests for the decision on a step that a composite calls out of order, over a program given as
//! lists.

use cargo_cgp_builder_mistakes::{
    ClassifyCompositeStepOutOfOrder as _, CompositeStepOutOfOrder, StepPlace,
};
use cargo_cgp_facts::WrittenType;

use crate::builder_mistakes::chain_cx::{CARET, COMPOSITE, ProgramCx, Trait, call_in, shop, step};

/// The mistake of the step `step` on `input`, which `producer` gives.
fn mistake(step: &str, input: &str, producer: &str) -> Option<CompositeStepOutOfOrder> {
    Some(CompositeStepOutOfOrder {
        step: step.to_owned(),
        place: StepPlace::Later {
            input: format!("printed {input}"),
            producer: producer.to_owned(),
        },
    })
}

/// The mistake of the step `step` that the body has run.
fn repeated(step: &str) -> Option<CompositeStepOutOfOrder> {
    Some(CompositeStepOutOfOrder {
        step: step.to_owned(),
        place: StepPlace::Earlier,
    })
}

/// The mistake at the caret, for a call on `receiver`.
fn classify_on(program: &ProgramCx, receiver: &str) -> Option<CompositeStepOutOfOrder> {
    program.classify_composite_step_out_of_order(CARET, &format!("printed {receiver}"))
}

/// The mistake at the caret, for a call on `self`.
fn classify(program: &ProgramCx) -> Option<CompositeStepOutOfOrder> {
    classify_on(program, "Self")
}

// Property: a call is reported only when it stands at the caret, in the impl of a composite, for
//   the method of a step that the chains run after the receiver.
// Relies on: the tests of the chains in `chain.rs`.
#[test]
fn a_step_is_reported_only_with_each_of_its_signs() {
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&shop()), expected);
    type Change = fn(&mut ProgramCx);
    let left: [(&str, Change); 8] = [
        ("no call at the caret", |program| {
            program.calls[0].0 = "elsewhere";
        }),
        ("a call in no impl", |program| {
            program.calls[0].1.impl_did = None;
        }),
        ("an impl by hand", |program| program.composites.clear()),
        ("a method of no step", |program| {
            program.calls[0].1.function = "close".to_owned();
        }),
        ("a trait that is no step", |program| {
            program.traits[1].is_step = false;
        }),
        ("a step that the chain lacks", |program| {
            program.bounds.remove(1);
        }),
        ("a type that no bound gives", |program| {
            program.bounds.remove(0);
        }),
        ("a type that a trait gives which is no step", |program| {
            program.traits[0].is_step = false;
        }),
    ];
    for (why, change) in left {
        let mut program = shop();
        change(&mut program);
        assert_eq!(classify(&program), None, "{why}");
    }
    for bound in [0, 1] {
        let mut program = shop();
        program.bounds[bound].0 = "another impl";
        assert_eq!(classify(&program), None, "a bound of another impl");
    }
}

// Property: the receiver is the type that the body has reached, by the whole text of a type. The
//   step is then too early, or repeated, or neither, and a type that no chain holds gives nothing.
#[test]
fn the_receiver_says_how_far_the_body_has_come() {
    let mut program = shop();
    program.calls = vec![call_in(COMPOSITE, 1, "build_cache")];
    let expected = mistake("build_cache", "WithDatabase", "build_database");
    for receiver in ["Self", "WithConfig"] {
        assert_eq!(classify_on(&program, receiver), expected, "{receiver}");
    }
    assert_eq!(classify_on(&program, "Built"), repeated("build_cache"));
    for receiver in ["WithDatabase", "With", "Extra"] {
        assert_eq!(classify_on(&program, receiver), None, "{receiver}");
    }
}

// Property: a step that is called through a type is never reported as repeated, and one that is
//   called too early is, as a method is.
// Concern: `WithConfig::build_config(self)` fails on the step's own output, although nothing has
//   run.
// Handled: only the receiver of a method is a value that the body has reached.
#[test]
fn a_type_before_the_step_does_not_say_what_has_run() {
    let mut program = shop();
    assert_eq!(
        classify_on(&program, "WithDatabase"),
        repeated("build_database")
    );
    program.calls[0].1.qualifier = Some(WrittenType::<ProgramCx>::Param("WithDatabase"));
    assert_eq!(classify_on(&program, "WithDatabase"), None);
    program.calls[0].1.qualifier = Some(WrittenType::<ProgramCx>::ImplSelf(COMPOSITE));
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&program), expected);
}

// Property: of several calls at the caret, the last one decides, whether it is a mistake or not.
#[test]
fn the_last_call_at_the_caret_decides() {
    let mut program = shop();
    program.calls.push(call_in(COMPOSITE, 2, "build_cache"));
    let last = mistake("build_cache", "WithDatabase", "build_database");
    assert_eq!(classify(&program), last);
    program.calls.push(call_in(COMPOSITE, 3, "close"));
    assert_eq!(classify(&program), None);
}

// Property: a step is known by the method of its trait, so a second trait with that method changes
//   nothing until the chain declares it.
#[test]
fn a_step_of_the_same_name_counts_in_the_chain_alone() {
    let mut program = shop();
    program
        .traits
        .insert(0, step("mall::BuildDatabase", "build_database"));
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&program), expected);
    program.bounds[1].1 = "mall::BuildDatabase";
    assert_eq!(classify(&program), expected);
}

// Property: a bound by a trait that is no step gives no type, even where it names one of the
//   chain's.
#[test]
fn a_trait_that_is_no_step_is_passed() {
    let mut program = shop();
    let maker = Trait {
        path: "shop::MakesConfig",
        method: "make",
        is_step: false,
    };
    program.traits.insert(0, maker);
    let of_maker = (COMPOSITE, "shop::MakesConfig", "Self", "WithConfig");
    program.bounds.insert(0, of_maker);
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&program), expected);
}
