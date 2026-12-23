[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rewrite.svg)](https://crates.io/crates/cargo-cgp-rewrite)
[![Docs.rs](https://docs.rs/cargo-cgp-rewrite/badge.svg)](https://docs.rs/cargo-cgp-rewrite)

# cargo-cgp-rewrite

**Naming the traits behind a component in a compiler error, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, does.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a mistake
in wiring them can reach you as an error about a trait that you never wrote, such as
`CanUseComponent`. When no other part of `cargo-cgp` has explained such an error, this crate
rewrites its text to name the trait that you did write. It looks that trait up in a map from each
component to its traits, which `cargo-cgp` fills in from the compiler:

```rust
use std::collections::HashMap;

use cargo_cgp_rewrite::{ComponentNameMap, ComponentTraitNames, RewriteMessage};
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
    HashMap::from([("app::GreeterComponent".to_owned(), greeter)])
}

let context = Names { names: ComponentNameMap::new(traits) };
let note = "required for `App` to implement `CanUseComponent<GreeterComponent>`";
assert_eq!(
    context.rewrite_message(note).as_deref(),
    Some("required for the context `App` to implement the consumer trait `CanGreet`"),
);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
