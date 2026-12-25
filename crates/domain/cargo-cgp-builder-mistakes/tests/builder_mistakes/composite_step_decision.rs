//! Tests for the decision on a step that a composite calls too early, over a program given as
//! lists.

use cargo_cgp_builder_mistakes::{ClassifyCompositeStepOutOfOrder as _, CompositeStepOutOfOrder};

use crate::builder_mistakes::chain_cx::{CARET, COMPOSITE, ProgramCx, Trait, call_in, shop, step};

/// The mistake of the step `step` on `input`, which `producer` gives.
fn mistake(step: &str, input: &str, producer: &str) -> Option<CompositeStepOutOfOrder> {
    Some(CompositeStepOutOfOrder {
        step: step.to_owned(),
        input: format!("printed {input}"),
        producer: producer.to_owned(),
    })
}

/// The mistake at the caret.
fn classify(program: &ProgramCx) -> Option<CompositeStepOutOfOrder> {
    program.classify_composite_step_out_of_order(CARET)
}

// Property: a call is reported only when it stands at the caret, in the impl of a composite, for a
//   method of a builder step that the impl bounds a type by, and a builder step gives that type.
// Concern: a step that the chain does not declare fails with the same error, and so does a step
//   that the body calls a second time.
// Handled: neither has a bound whose type another step gives, so rustc's error stays.
#[test]
fn a_step_is_reported_only_with_each_of_its_signs() {
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&shop()), expected);
    type Change = fn(&mut ProgramCx);
    let left: [(&str, Change); 9] = [
        ("no call at the caret", |program| {
            program.calls[0].0 = "elsewhere";
        }),
        ("a call in no impl", |program| {
            program.calls[0].1.impl_did = None;
        }),
        ("an impl by hand", |program| program.composites.clear()),
        ("a method of no trait", |program| {
            program.calls[0].1.function = "close".to_owned();
        }),
        ("a trait that is no step", |program| {
            program.traits[1].is_step = false;
        }),
        ("a step that the chain lacks", |program| {
            program.bounds.remove(1);
        }),
        ("a step on `Self`", |program| {
            program.calls[0].1.function = "build_config".to_owned();
        }),
        ("a type that no bound gives", |program| {
            program.outputs.remove(0);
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
    let mut other = shop();
    other.bounds[1].0 = "another impl";
    assert_eq!(classify(&other), None, "the bound of another impl");
    let mut other = shop();
    other.outputs[0].0 = "another impl";
    assert_eq!(classify(&other), None, "the output of another impl");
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

// Property: the steps of the called name are tried in their order, and for each, the types that the
//   impl bounds by it in theirs. The first type that a step gives is reported, and a type or a step
//   without one is passed.
// Concern: with two chains, or a bound that the program adds, several pairs fit one call.
// Handled: the order of the two lists decides, as the compiler gives them.
#[test]
fn the_first_type_that_a_step_gives_is_reported() {
    let mut program = shop();
    program
        .traits
        .insert(0, step("mall::BuildDatabase", "build_database"));
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&program), expected, "the first step has no bound");
    let of_mall = (COMPOSITE, "mall::BuildDatabase", "WithDatabase");
    program.bounds.push(of_mall);
    let expected = mistake("build_database", "WithDatabase", "build_database");
    assert_eq!(classify(&program), expected, "the first step decides");

    let mut program = shop();
    let own = |ty| (COMPOSITE, "shop::BuildDatabase", ty);
    program.bounds.insert(0, own("Self"));
    program.bounds.insert(1, own("Built"));
    let expected = mistake("build_database", "Built", "build_cache");
    assert_eq!(classify(&program), expected, "the first type that is given");
}

// Property: a step on `Self` is reported when a bound names `Self` as the output of a step.
// Concern: no step of a chain has that output, so a repeated first step is left.
// Handled: a composite's own bound can name such an output, and it counts as any other.
#[test]
fn a_step_on_self_is_reported_when_a_bound_gives_self() {
    let mut program = shop();
    program.calls = vec![call_in(COMPOSITE, 1, "build_config")];
    assert_eq!(classify(&program), None);
    program
        .outputs
        .insert(0, (COMPOSITE, "shop::BuildCache", "Self"));
    let expected = mistake("build_config", "Self", "build_cache");
    assert_eq!(classify(&program), expected);
}

// Property: the producer is the first builder step that gives the type. A trait that gives it and
//   is no step is passed.
#[test]
fn the_first_step_that_gives_a_type_is_its_producer() {
    let mut program = shop();
    let maker = Trait {
        path: "shop::MakesConfig",
        method: "make",
        is_step: false,
    };
    program.traits.insert(0, maker);
    let given = |path| (COMPOSITE, path, "WithConfig");
    program.outputs.insert(0, given("shop::MakesConfig"));
    let expected = mistake("build_database", "WithConfig", "build_config");
    assert_eq!(classify(&program), expected);
    program.outputs.insert(0, given("shop::BuildCache"));
    let expected = mistake("build_database", "WithConfig", "build_cache");
    assert_eq!(classify(&program), expected);
}
