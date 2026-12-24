[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-dispatch.svg)](https://crates.io/crates/cargo-cgp-dispatch)
[![Docs.rs](https://docs.rs/cargo-cgp-dispatch/badge.svg)](https://docs.rs/cargo-cgp-dispatch)

# cargo-cgp-dispatch

**The causes of a CGP error that lie in a dispatched variant, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it can
implement a trait for an enum by calling the implementation of each variant's payload. The enum then
lacks the trait when one payload does. `cargo-cgp` names that payload and says how to give it the
trait. This crate holds those causes with their sentences, code, and suggested fixes:

```rust
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cargo_cgp_dispatch::{
    DescribePayloadWithoutTrait, HelpPayloadWithoutTrait, PayloadFix, PayloadWithoutTrait,
};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribePayloadWithoutTrait,
        CauseHelperComponent: HelpPayloadWithoutTrait,
    }
}

let cause = PayloadWithoutTrait {
    payload: "Square".to_owned(),
    variant: "Square".to_owned(),
    trait_name: "HasArea".to_owned(),
    owner: Some("Shape".to_owned()),
    fix: PayloadFix { local: true },
};

assert_eq!(App.cause_code(&cause), "CGP-E130");
assert_eq!(
    App.describe_cause(&cause),
    "the payload `Square` of the variant `Square` does not implement `HasArea`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["implement `HasArea` for `Square`: `#[cgp_auto_dispatch]` implements it for `Shape` by calling \
      each variant's payload"],
);
```

It also finds which implementation gives the associated type of a dispatched variant, where that is
another type than the program requires. The provider `SearchDispatchedOwner` follows the wiring of a
context from the enum to that implementation. It asks its context for the facts about the program
that it needs, such as what an impl requires. The compiler side of `cargo-cgp` answers them and
finds the causes, so this crate never sees a compiler type. Each kind of cause is a plain struct,
and a context chooses the provider that words it.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
