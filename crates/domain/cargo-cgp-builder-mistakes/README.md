[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-builder-mistakes.svg)](https://crates.io/crates/cargo-cgp-builder-mistakes)
[![Docs.rs](https://docs.rs/cargo-cgp-builder-mistakes/badge.svg)](https://docs.rs/cargo-cgp-builder-mistakes)

# cargo-cgp-builder-mistakes

**The mistakes in the body of a CGP builder, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp),
CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it can
build a value in steps, each of which fills in some of its fields. A builder made of several steps
declares their order, and its body must call them in that order. A step called too early fails on a
type parameter that says little to a reader. `cargo-cgp` names the step that must run first. This
crate holds that mistake with its code, message, and suggested fix:

```rust
use cargo_cgp_builder_mistakes::{
    CompositeStepOutOfOrder, HelpCompositeStepOutOfOrder, PlanCompositeStepOutOfOrder, StepPlace,
};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanCompositeStepOutOfOrder,
        ClassHelperComponent: HelpCompositeStepOutOfOrder,
    }
}

let mistake = CompositeStepOutOfOrder {
    step: "build_database".to_owned(),
    place: StepPlace::Later {
        input: "WithConfig".to_owned(),
        producer: "build_config".to_owned(),
    },
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E072] the builder step `build_database` runs on `WithConfig`, the output of `build_config` \
     in the chain that `#[use_builder]` declares",
);
assert_eq!(
    App.class_helps(&mistake),
    ["call `build_config` first, as the chain declares"],
);
```

The mistake is a plain struct, and a context chooses the provider that words it. A step that the
body calls again, after it has run, is the same mistake with `StepPlace::Earlier`.

The crate also decides whether a compiler error is about this mistake.
`CompositeStepOutOfOrderStage` takes the errors on a type parameter without the called method. It
reads the error itself first, and then asks about the program: which call stands where the error
points, whether `#[cgp_builder]` wrote the implementation around it, and which steps the bounds of
that implementation declare. It then follows the steps from the type that the call is on, so a
builder with several chains gets the step of the chain that the call is in. A test can answer the
questions from lists, since neither they nor the answers name a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
