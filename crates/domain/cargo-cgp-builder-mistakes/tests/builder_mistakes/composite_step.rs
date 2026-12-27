//! Tests for the wording of a composite step called out of order (`[CGP-E072]`).

use cargo_cgp_builder_mistakes::{
    CompositeStepOutOfOrder, HelpCompositeStepOutOfOrder, PlanCompositeStepOutOfOrder, StepPlace,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

// Property: for all m: CompositeStepOutOfOrder of a later step, the header names m.step, m.input,
//   and m.producer each once and in that role, and the help names m.producer as the step to call
//   first. The input and the producer differ from the step in every role, so a swapped field shows.
#[test]
fn the_out_of_order_step_names_its_input_and_the_step_that_produces_it() {
    let model = CompositeStepOutOfOrder {
        step: "build_database".to_owned(),
        place: StepPlace::Later {
            input: "WithConfig".to_owned(),
            producer: "build_config".to_owned(),
        },
    };
    assert_eq!(
        PlanCompositeStepOutOfOrder::plan_class(&(), &model).header,
        "[CGP-E072] the builder step `build_database` runs on `WithConfig`, the output of \
         `build_config` in the chain that `#[use_builder]` declares",
    );
    assert_eq!(
        HelpCompositeStepOutOfOrder::class_helps(&(), &model),
        ["call `build_config` first, as the chain declares"],
    );
}

// Property: for a step that has run, the header names the step alone and says that it runs again,
//   and the help removes the call.
#[test]
fn a_repeated_step_is_named_alone() {
    let model = CompositeStepOutOfOrder {
        step: "build_config".to_owned(),
        place: StepPlace::Earlier,
    };
    assert_eq!(
        PlanCompositeStepOutOfOrder::plan_class(&(), &model).header,
        "[CGP-E072] the builder step `build_config` is called again, after the chain that \
         `#[use_builder]` declares has run it",
    );
    assert_eq!(
        HelpCompositeStepOutOfOrder::class_helps(&(), &model),
        ["remove this call of `build_config`"],
    );
}
