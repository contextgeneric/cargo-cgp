[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-wiring-overflow.svg)](https://crates.io/crates/cargo-cgp-wiring-overflow)
[![Docs.rs](https://docs.rs/cargo-cgp-wiring-overflow/badge.svg)](https://docs.rs/cargo-cgp-wiring-overflow)

# cargo-cgp-wiring-overflow

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, says of a
component's wiring that never ends at an implementation.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and the wiring
of a component can lead back to itself, or ask for a larger type at every step. The compiler then
stops with an overflow and suggests a higher recursion limit, which does not help. This crate writes
the message that `cargo-cgp` shows instead. It names the trait that you wrote, says why its wiring
never resolves, and points at the provider to replace:

```rust
use std::collections::HashMap;

use cargo_cgp_rewrite::{ComponentNameMap, ComponentTraitNames};
use cargo_cgp_wiring_overflow::{
    OverflowStep, RewriteWiringOverflow, WiringOverflow, wiring_overflow_help,
};
use cgp::prelude::*;

#[derive(HasField)]
struct Names {
    names: ComponentNameMap,
}

fn traits() -> HashMap<String, ComponentTraitNames> {
    let greeter = ComponentTraitNames {
        consumer: "CanGreet".to_owned(),
        provider: "Greeter".to_owned(),
        params: 0,
    };
    HashMap::from([("GreeterComponent".to_owned(), greeter)])
}

// `UseContext` provides `Greeter` for `App` through `App`'s own `CanGreet`, which needs it again.
let cycle = WiringOverflow::Cycle {
    closing: Some(OverflowStep {
        provider: "UseContext".to_owned(),
        provider_trait: "Greeter".to_owned(),
        context: "App".to_owned(),
        requires: "CanGreet".to_owned(),
        required_of: "App".to_owned(),
    }),
};

let context = Names { names: ComponentNameMap::new(traits) };
let message = "overflow evaluating the requirement `App: CanUseComponent<GreeterComponent>`";
assert_eq!(
    context.rewrite_wiring_overflow(message, &cycle).as_deref(),
    Some(
        "[CGP-E020] the wiring for the consumer trait `CanGreet` on context `App` never resolves, \
         because the lookup leads back to itself"
    ),
);
assert_eq!(
    wiring_overflow_help(&cycle),
    "wire a provider in place of `UseContext`, which provides `Greeter` for `App` by requiring \
     `CanGreet` on `App` again",
);
```

The crate also recognizes the compiler's advice to raise the limit, so `cargo-cgp` can leave it out.
An overflow can also follow from an earlier error, such as one on a name that does not resolve.
`OverflowReason` tells such an overflow apart from wiring that never ends. It needs no message of
its own, since the earlier error says what to correct.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
