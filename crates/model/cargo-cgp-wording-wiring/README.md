[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-wording-wiring.svg)](https://crates.io/crates/cargo-cgp-wording-wiring)
[![Docs.rs](https://docs.rs/cargo-cgp-wording-wiring/badge.svg)](https://docs.rs/cargo-cgp-wording-wiring)

# cargo-cgp-wording-wiring

**The wording that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, gives
each root cause and each class of mistake, as one table.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains a mistake in the wiring in terms of the program instead of the generated code. The crate of
each domain, such as `cargo-cgp-fields`, holds the sentences and fixes for its own mistakes, as
providers that a context chooses. This crate makes that choice once, in the table `SharedWordings`,
so a context that delegates to it words them all:

```rust
use std::collections::HashSet;

use cargo_cgp_cause::{
    CanMergeCauses, CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent,
    CauseReconcilerComponent, ChainNode, DepNode, FixClearerComponent, LeafTypeProviderComponent,
    Subject, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_diagnosis_plan::{FailureClassWorderComponent, PlanResolved, RenderNote};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, Resolved, ResolvedClass};
use cargo_cgp_plan::DiagKind;
use cargo_cgp_rewrite::ComponentNameMap;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;

/// A context with every shipped wording that the message of a failure needs.
#[derive(HasField)]
struct App {
    names: ComponentNameMap,
}

delegate_components! {
    App {
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseDescriberComponent,
            CauseGrouperComponent,
            CauseHelperComponent,
            CauseReconcilerComponent,
            FailureClassWorderComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
}

let app = App {
    names: ComponentNameMap::new(Default::default),
};

// The context `Rectangle` lacks the `height` field that its area provider reads.
let missing = Leaf::Field(Field {
    name: "height".to_owned(),
    owner: "Rectangle".to_owned(),
    issue: FieldIssue::Missing,
    fix: FieldFix {
        confirmed: true,
        ..FieldFix::default()
    },
});
let step = DepNode::Consumer {
    trait_ref: "CanCalculateArea".to_owned(),
    subject: Subject::Type("Rectangle".to_owned()),
    is_context: true,
};
let path = vec![ChainNode::<App>::Hop(step), ChainNode::<App>::Leaf(missing.clone())];
let resolved = Resolved {
    context: "Rectangle".to_owned(),
    consumers: vec!["CanCalculateArea".to_owned()],
    class: ResolvedClass::Consumer(ConsumerFailure),
    subject_is_context: true,
    causes: app.from_sub_chains([(missing, path)]),
    growing: None,
};

let message = "the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied";
let plan = app.plan_resolved(DiagKind::Check, Some(message), &resolved);

assert_eq!(
    plan.header.as_deref(),
    Some("[CGP-E001] missing field `height` on `Rectangle`"),
);
assert_eq!(plan.helps, ["add the field `height` to `Rectangle`"]);
assert_eq!(
    app.render_note(&plan.note, &mut HashSet::new()),
    ["\
root cause: [CGP-E110] missing field `height` on `Rectangle`
this is required through the dependency chain:
  [CGP-E101] consumer trait impl `CanCalculateArea` for context `Rectangle`
  └─ [CGP-E110] missing field `height` on `Rectangle`"],
);
```

A context may still choose another provider for any of these components. An endless lookup is not in
the table, since `cargo-cgp-wiring-overflow` words that mistake alone. The compiler side of
`cargo-cgp` finds the mistakes, and this crate never sees a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
