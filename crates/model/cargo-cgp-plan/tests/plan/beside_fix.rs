//! Tests for the plan of a class whose structured suggestion carries the fix.

use cargo_cgp_plan::{
    CanPlanClass, ClassPlan, ClassPlanner, ClassPlannerComponent, PlanBesideFix, SpanPolicy,
};
use cgp::prelude::*;

/// A key that the wiring spells wrong.
struct MisspelledKey;

/// Plans it with a note and a help of its own.
#[cgp_impl(new PlanMisspelledKey)]
impl ClassPlanner<MisspelledKey> {
    fn plan_class(&self, _class: &MisspelledKey) -> ClassPlan {
        ClassPlan {
            header: "unknown key `GreterComponent`".to_owned(),
            notes: vec!["the key names no component".to_owned()],
            helps: vec!["write `GreeterComponent`".to_owned()],
        }
    }

    fn span_policy(&self, _class: &MisspelledKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanMisspelledKey,
    }
}

// Property: the plan beside a fix is the class's plan without its helps, since the fix carries what
//   the help names. The header, the notes, and the spans that stay are the context's.
// Reaches: the class has a note and a help, and a span policy that is not the first of its enum.
#[test]
fn the_plan_beside_a_fix_drops_the_helps_alone() {
    let plan = App.plan_class(&MisspelledKey);
    assert!(!plan.notes.is_empty() && !plan.helps.is_empty(), "{plan:?}");
    assert_eq!(
        <PlanBesideFix as ClassPlanner<App, _>>::plan_class(&App, &MisspelledKey),
        ClassPlan {
            helps: Vec::new(),
            ..plan
        }
    );
    assert_eq!(
        <PlanBesideFix as ClassPlanner<App, _>>::span_policy(&App, &MisspelledKey),
        SpanPolicy::Primary
    );
}
