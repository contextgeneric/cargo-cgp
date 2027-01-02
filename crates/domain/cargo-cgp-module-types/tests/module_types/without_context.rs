//! Tests for the wording of a module type without its context.

use cargo_cgp_module_types::{
    HelpModuleTypeWithoutContext, ModuleTypeWithoutContext, PlanModuleTypeWithoutContext,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

// Property: the help writes the context after the type's name, with a `_` for each parameter after
//   it, and a gap where the context is unknown. It has the path that the body writes, and the
//   header the type's own name. The note stands only where a macro's call kept the context away.
#[test]
fn the_context_is_written_after_the_name() {
    let mut mistake = ModuleTypeWithoutContext {
        name: "Slot".to_owned(),
        written: "Slot".to_owned(),
        context: Some("App".to_owned()),
        params_after_context: 0,
        macro_call: None,
    };
    assert_eq!(
        PlanModuleTypeWithoutContext::plan_class(&(), &mistake).header,
        "[CGP-E074] the context of the module type `Slot` cannot be inferred"
    );
    assert_eq!(
        HelpModuleTypeWithoutContext::class_helps(&(), &mistake),
        ["write the context after the type's name, as `Slot::<App>`"]
    );
    assert!(
        PlanModuleTypeWithoutContext::plan_class(&(), &mistake)
            .notes
            .is_empty()
    );

    mistake.written = "super::Place".to_owned();
    assert_eq!(
        PlanModuleTypeWithoutContext::plan_class(&(), &mistake).header,
        "[CGP-E074] the context of the module type `Slot` cannot be inferred"
    );
    assert_eq!(
        HelpModuleTypeWithoutContext::class_helps(&(), &mistake),
        ["write the context after the type's name, as `super::Place::<App>`"]
    );

    mistake.written = "Slot".to_owned();
    mistake.context = None;
    mistake.params_after_context = 2;
    mistake.macro_call = Some("matches".to_owned());
    assert_eq!(
        HelpModuleTypeWithoutContext::class_helps(&(), &mistake),
        [
            "write the context after the type's name, as `Slot::<…, _, _>` with the context in \
             place of `…`"
        ]
    );
    assert_eq!(
        PlanModuleTypeWithoutContext::plan_class(&(), &mistake).notes,
        [
            "CGP's macros write the context of a module type into a body, but not inside the call \
             of another macro, such as this `matches!`"
        ]
    );
}
