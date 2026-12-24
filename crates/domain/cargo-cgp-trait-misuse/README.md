[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-trait-misuse.svg)](https://crates.io/crates/cargo-cgp-trait-misuse)
[![Docs.rs](https://docs.rs/cargo-cgp-trait-misuse/badge.svg)](https://docs.rs/cargo-cgp-trait-misuse)

# cargo-cgp-trait-misuse

**The traits that a CGP provider uses in the wrong place, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, called
providers. A pluggable trait comes in two forms: a consumer trait, which code calls, and a provider
trait, which a provider implements. The compiler reports a mix-up of the two through types that a
macro generates. `cargo-cgp` names the trait to write instead. This crate holds those mistakes with
their codes, messages, and suggested fixes: a consumer trait where a provider's header or a bound on
an inner provider needs the provider trait, and a provider trait listed as a dependency. It also
holds a header that names a trait outside CGP, and a provider written without its macro:

```rust
use cargo_cgp_plan::{CanPlanClass, ClassPlannerComponent};
use cargo_cgp_trait_misuse::{ConsumerTraitInProviderImpl, PlanConsumerTraitInProviderImpl};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanConsumerTraitInProviderImpl,
    }
}

let mistake = ConsumerTraitInProviderImpl {
    consumer: "CanCalculateArea".to_owned(),
    provider: "AreaCalculator".to_owned(),
    arguments: Vec::new(),
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E032] `CanCalculateArea` is a consumer trait, but a `#[cgp_impl]` provider must implement \
     its provider trait `AreaCalculator`",
);
assert_eq!(
    plan.helps,
    ["change the impl header to target the provider trait: `impl AreaCalculator` (not `impl \
      CanCalculateArea`)"],
);
```

Each class of mistake is a plain struct, and a context chooses the provider that words it. The
compiler side of `cargo-cgp` recognizes the mistakes, and this crate never sees a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
