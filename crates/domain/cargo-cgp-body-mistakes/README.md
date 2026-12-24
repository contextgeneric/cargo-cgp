[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-body-mistakes.svg)](https://crates.io/crates/cargo-cgp-body-mistakes)
[![Docs.rs](https://docs.rs/cargo-cgp-body-mistakes/badge.svg)](https://docs.rs/cargo-cgp-body-mistakes)

# cargo-cgp-body-mistakes

**The mistakes in a CGP function that handles errors or logs, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it lets a
function raise errors and log events without fixing the types that they use. `#[handle_error]` and
`#[handle_log]` give the function's body short calls for this. The compiler reports a mistake in
such a call through types and traits that the body never names. `cargo-cgp` names the call and its
fix. This crate holds those mistakes with their codes and messages: a `?` or a `.wrap_error()` on an
error of another type, a `.raise_error()` whose type nothing declares, and a log field that cannot
be logged:

```rust
use cargo_cgp_body_mistakes::{PlanWrapForeignError, WrapForeignError};
use cargo_cgp_plan::{CanPlanClass, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanWrapForeignError,
    }
}

let mistake = WrapForeignError {
    source: "ParseIntError".to_owned(),
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E082] `.wrap_error()` wraps the context's abstract `Error`, but this `Result` holds a \
     `ParseIntError`",
);
assert_eq!(
    plan.helps,
    ["raise and wrap it in one call: replace `.wrap_error(…)` with \
      `.raise_and_wrap_error::<ParseIntError>(…)`"],
);
```

A log field has no help when its type implements neither `Debug` nor `Display`. The crate also
decides which mistake an error is, from plain facts, and recognizes three of the compiler's messages
about one. Each class of mistake is a plain struct, and a context chooses the provider that words
it. The compiler side of `cargo-cgp` recognizes the mistakes, and this crate never sees a compiler
type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
