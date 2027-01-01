[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-bounds.svg)](https://crates.io/crates/cargo-cgp-bounds)
[![Docs.rs](https://docs.rs/cargo-cgp-bounds/badge.svg)](https://docs.rs/cargo-cgp-bounds)

# cargo-cgp-bounds

**The causes of a CGP error that lie in an unmet bound, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and an
implementation can require more of the types that it works with. When such a requirement fails,
`cargo-cgp` states it as the cause, even where the compiler reports a trait further up. This crate
holds the causes that are a bound, or an associated type of the wrong type, with their sentences,
codes, and suggested fixes:

```rust
use cargo_cgp_bounds::{DescribeUnboundedParameter, HelpUnboundedParameter, UnboundedParameter};
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribeUnboundedParameter,
        CauseHelperComponent: HelpUnboundedParameter,
    }
}

let cause = UnboundedParameter {
    param: "Context".to_owned(),
    trait_name: "CanGreet".to_owned(),
    item: "run".to_owned(),
    bound: Some("Context: CanGreet".to_owned()),
};

assert_eq!(App.cause_code(&cause), "CGP-E129");
assert_eq!(
    App.describe_cause(&cause),
    "the type parameter `Context` of `run` is not bounded by `CanGreet`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["add the bound `Context: CanGreet` to `run`"],
);
```

It also finds three of these kinds. `CanNameOrdinaryBound` restates a bound that fails, and says
what the field of a provider chosen at runtime must hold, where the bound is on that field.
`CanNameAssocTypeMismatch` names an associated type that is another type than the required one, with
both types and, where a context chooses the type by its wiring, the component to wire.
`CanNameAbstractTypeBound` names a type that a context chose in this way, and that lacks a trait
which the choice has to implement. Each asks its context for the facts about the program that it
needs, such as the name of a field. The compiler side of `cargo-cgp` answers them, so this crate
never sees a compiler type. Each kind of cause is a plain struct, and a context chooses the provider
that words it.

`cargo-cgp` asks about each kind of cause in turn, by a list of cases that
[`cargo-cgp-leaf-case`](https://crates.io/crates/cargo-cgp-leaf-case) describes. `ClassifyAssocType`
is the case for an associated type, `ClassifyRemainingMismatch` that for the type of a field whose
tag names none, `ClassifyAbstractTypeBound` that for a chosen type without a bound, and
`ClassifyOrdinaryBound` the last one, which takes any bound that is left.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
