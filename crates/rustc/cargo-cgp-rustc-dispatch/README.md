[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-dispatch.svg)](https://crates.io/crates/cargo-cgp-rustc-dispatch)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-dispatch/badge.svg)](https://docs.rs/cargo-cgp-rustc-dispatch)

# cargo-cgp-rustc-dispatch

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an enum whose variants a call is passed on to.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP can pass a call on an enum to
the value that its variant holds, which then has to implement the trait. When it does not, the fix
depends on that value's type: a program can add an impl to its own type, and seldom to another. This
crate tells the two apart:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use std::marker::PhantomData;

use cargo_cgp_dispatch::{CanRecognizeLocalPayload, LocalPayloadRecognizerComponent};
use cargo_cgp_facts::TyTypeProviderComponent;
use cargo_cgp_rustc_dispatch::RecognizeByOrphanRule;
use cargo_cgp_rustc_testing::with_subject;
use cgp::prelude::*;
use rustc_middle::ty::Ty;

/// A context that answers this one question.
struct App<'tcx>(PhantomData<Ty<'tcx>>);

delegate_components! {
    <'tcx> App<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        LocalPayloadRecognizerComponent: RecognizeByOrphanRule,
    }
}

for (ty, local) in [("Circle", true), ("&'static Circle", true), ("String", false)] {
    with_subject("pub struct Circle;", &format!("Subject = {ty}"), |_, payload, _| {
        assert_eq!(App(PhantomData).is_local_payload(payload), local);
    });
}
```

A reference, `Box`, and `Pin` pass Rust's rule for such an impl on to the type inside them, so a
borrowed or boxed type of the program counts as its own. A trait object counts for its trait.

The decisions are in the crate `cargo-cgp-dispatch`, which uses no compiler. It asks its context for
each fact, and the providers of this crate answer. They tell whether a trait is dispatched by
`#[cgp_auto_dispatch]`, whether a payload has an impl of the trait for any arguments, whether an
enum declares a variant, what its first variant holds, and whether a provider is `UseContext`.

`DispatchReaders` holds the answers to the questions that `cargo-cgp-dispatch` defines. A context
that joins `DefaultNamespace` wires them all with one entry, `@cargo_cgp.dispatch: DispatchReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
