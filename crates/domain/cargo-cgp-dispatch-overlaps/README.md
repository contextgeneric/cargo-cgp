[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-dispatch-overlaps.svg)](https://crates.io/crates/cargo-cgp-dispatch-overlaps)
[![Docs.rs](https://docs.rs/cargo-cgp-dispatch-overlaps/badge.svg)](https://docs.rs/cargo-cgp-dispatch-overlaps)

# cargo-cgp-dispatch-overlaps

**The impls that overlap a dispatched CGP trait, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and
`#[cgp_auto_dispatch]` implements a trait for every enum whose variants can be taken apart. An impl
written by hand for such a type overlaps the macro's, and so does one for a type of another crate,
which may become such an enum later. The compiler then reports two conflicting impls, one of which
the program never wrote. `cargo-cgp` says why they overlap and what to write instead. This crate
holds that mistake with its code, message, and suggested fix, which depends on the type that the
impl names:

```rust
use cargo_cgp_dispatch_overlaps::{
    AutoDispatchOverlap, HelpAutoDispatchOverlap, OverlapTarget, PlanAutoDispatchOverlap,
};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanAutoDispatchOverlap,
        ClassHelperComponent: HelpAutoDispatchOverlap,
    }
}

let mistake = AutoDispatchOverlap {
    trait_name: "HasArea".to_owned(),
    self_ty: "Shape".to_owned(),
    target: OverlapTarget::Extensible,
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E023] `#[cgp_auto_dispatch]` implements `HasArea` for every extensible type, so the impl \
     for `Shape` overlaps it",
);
assert_eq!(
    App.class_helps(&mistake),
    ["remove the impl for `Shape`, or use `#[derive_dispatch]` on a component for an enum whose \
      behavior differs from its payloads'"],
);
```

The mistake is a plain struct, and a context chooses the provider that words it.

The crate also decides which conflicts are about this mistake. `AutoDispatchOverlapStage` takes the
errors on two conflicting impls. It reads the error itself first, and then asks about the program:
which impls stand at the two places, which of them the macro wrote, and what type the other one is
for. A test can answer all of that from lists, since neither the questions nor the answers name a
compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
