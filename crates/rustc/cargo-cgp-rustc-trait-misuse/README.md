[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-trait-misuse.svg)](https://crates.io/crates/cargo-cgp-rustc-trait-misuse)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-trait-misuse/badge.svg)](https://docs.rs/cargo-cgp-rustc-trait-misuse)

# cargo-cgp-rustc-trait-misuse

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a trait that stands in the wrong place.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A pluggable trait comes in two
forms: a consumer trait, which code calls, and a provider trait, which an implementation is written
for. A program that lists the provider trait among its dependencies gets errors about types that a
macro generates. This crate reads what the program itself wrote:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_testing::{trait_named, with_resolved_tcx};
use cargo_cgp_rustc_trait_misuse::names_provider_trait_in_uses;

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_fn]
    #[uses(Greeter)]
    pub fn wave(&self) {}
    #[cgp_fn]
    #[uses(CanGreet)]
    pub fn shout(&self) {}
";

with_resolved_tcx(program, |tcx| {
    let provider_trait = trait_named(tcx, "Greeter");
    let misuses = |name| {
        let mut impls = tcx.all_impls(trait_named(tcx, name));
        names_provider_trait_in_uses(tcx, impls.next().expect("an impl"), provider_trait)
    };
    assert!(misuses("Wave"));
    assert!(!misuses("Shout"));
});
```

The compiler rejects such a program while it works out the impls. The function therefore asks the
compiler nothing about the impl itself, and reads the source as the macros expanded it.

The decisions are in the crate `cargo-cgp-trait-misuse`, which uses no compiler. It asks its context
for each fact, and the providers of this crate answer. They list the impls that CGP's macros give a
context parameter and the impls for the type at a place, count a trait's type parameters, and tell
whether a provider lacks the marker that a macro writes beside its impl.

`TraitMisuseReaders` holds the answers to the questions that `cargo-cgp-trait-misuse` defines. A
context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.trait_misuse: TraitMisuseReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
