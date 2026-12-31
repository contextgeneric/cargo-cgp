[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-diagnosis-plan.svg)](https://crates.io/crates/cargo-cgp-diagnosis-plan)
[![Docs.rs](https://docs.rs/cargo-cgp-diagnosis-plan/badge.svg)](https://docs.rs/cargo-cgp-diagnosis-plan)

# cargo-cgp-diagnosis-plan

**The message of a wiring failure, composed from its class and its root causes, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, shows it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a mistake
in the wiring reaches you as an error about the code its macros generate. Once `cargo-cgp` has found
the root causes of such an error, this crate composes the message: the headline with its
`[CGP-Exxx]` code, the suggested fixes, and the note with the dependency chain that leads to each
cause. It asks a context for the sentence of each cause, so it words none itself. It does word the
class of the failure, which names the traits that fail and what kind they are:

```rust
use cargo_cgp_diagnosis_plan::{
    CanWordFailureClass, FailedSubject, FailureClassWorderComponent, WordConsumerFailure,
};
use cargo_cgp_leaf::ConsumerFailure;
use cgp::prelude::*;

/// A context that words this one class of failure.
struct App;

delegate_components! {
    App {
        FailureClassWorderComponent: WordConsumerFailure,
    }
}

let subject = FailedSubject {
    consumers: &["CanCalculateArea".to_owned()],
    context: "Rectangle",
    is_context: true,
};

assert_eq!(App.class_code(&ConsumerFailure), "CGP-E001");
assert_eq!(
    App.class_sentence(&ConsumerFailure, &subject),
    "the consumer trait `CanCalculateArea` is not implemented for context `Rectangle`",
);
```

The headline states the causes in place of this sentence when one sentence can hold them all.
Otherwise it keeps the sentence and counts the causes. A field or an associated type of the wrong
type is a class without such a sentence, since the cause is its headline.

The plan keeps the compiler's own headline in these cases:

- It already states a bound that is the cause. Only an empty list and the `'static` of a trait
  object are then written as the program writes them.
- It states what the only cause needs in turn, such as `Cents: From<Dollars>` for the cause
  `Dollars: Into<Cents>`.
- It is not about an unmet bound, a type mismatch, or a failed method call.

The crate also finds which failures share a cause, so that `cargo-cgp` can report them in one block.
It never sees a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
