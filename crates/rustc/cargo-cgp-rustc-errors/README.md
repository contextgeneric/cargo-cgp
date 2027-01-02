[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-errors.svg)](https://crates.io/crates/cargo-cgp-rustc-errors)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-errors/badge.svg)](https://docs.rs/cargo-cgp-rustc-errors)

# cargo-cgp-rustc-errors

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an error that a context cannot raise.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A CGP context chooses how each
type of error becomes its own. The crate `cargo-cgp-errors` decides what a program can do when an
error has no such way, without the compiler. It asks a context for each fact that it needs. The
providers here answer from the compiler, for any context that holds the compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_errors::{CanCheckFormat as _, FormatCheckerComponent, FormatTrait};
use cargo_cgp_facts::TyTypeProviderComponent;
use cargo_cgp_rustc_errors::AskSolverForFormat;
use cargo_cgp_rustc_testing::with_subject;
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        FormatCheckerComponent: AskSolverForFormat,
    }
}

with_subject("", "Subject = Vec<u8>", |tcx, source, _| {
    let cx = Cx { tcx };
    assert!(cx.is_formatted_by(source, FormatTrait::Debug));
    assert!(!cx.is_formatted_by(source, FormatTrait::Display));
});
```

The other providers read which error a requirement is about, and which type has to change so that
this error implements Rust's `Error` trait. Where a provider should raise the error, they read that
provider and its context. They also read which provider the context's wiring names for raising
errors.

`ErrorReaders` holds the answers to the questions that `cargo-cgp-errors` defines. A context that
joins `DefaultNamespace` wires them all with one entry, `@cargo_cgp.errors: ErrorReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
