[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-resolver.svg)](https://crates.io/crates/cargo-cgp-rustc-resolver)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-resolver/badge.svg)](https://docs.rs/cargo-cgp-rustc-resolver)

# cargo-cgp-rustc-resolver

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, rewrites a
diagnostic around its root cause.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. Most errors of a CGP program say
that some requirement is not met, and the reason lies several steps below it. This crate decides
which diagnostics are worth a search for that reason, asks a context to find it, and writes what it
finds into the diagnostic. When nothing is found, it still replaces the generated names in the
message by the traits that the program declares:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;

use std::collections::HashMap;

use cargo_cgp_rewrite::{ComponentNameMap, ComponentTraitNames};
use cargo_cgp_rustc_diag::main_message_text;
use cargo_cgp_rustc_resolver::RewriteDiagnostic as _;
use cgp::prelude::*;
use rustc_errors::{DiagInner, Level};

/// A context that knows the traits behind each component.
#[derive(HasField)]
struct Cx {
    names: ComponentNameMap,
}

let cx = Cx {
    names: ComponentNameMap::new(|| {
        let names = ComponentTraitNames {
            consumer: "CanGreet".to_owned(),
            provider: "Greeter".to_owned(),
            params: 0,
        };
        HashMap::from([("GreeterComponent".to_owned(), names)])
    }),
};
let message =
    "the trait bound `GreetHello: IsProviderFor<GreeterComponent, App>` is not satisfied";
let mut diag = DiagInner::new(Level::Error, message);

assert!(cx.rewrite_diagnostic(&mut diag));
let header = main_message_text(&diag).expect("the message is plain text");
assert!(header.contains("the provider trait `Greeter` with context `App`"));
```

The search itself is a list of ways to find the failed requirement, which the context chooses. The
crate starts no search for an error with another subject, such as one on two implementations that
overlap. It does start one for an unknown method and for an argument of the wrong type. A call that
builds a struct field by field, or that takes an enum apart variant by variant, can fail with
either.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
