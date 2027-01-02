[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-builder-mistakes.svg)](https://crates.io/crates/cargo-cgp-rustc-builder-mistakes)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-builder-mistakes/badge.svg)](https://docs.rs/cargo-cgp-rustc-builder-mistakes)

# cargo-cgp-rustc-builder-mistakes

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about the steps of a builder.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP can build a value in steps,
and a builder made of several steps names what each one gives. The crate
`cargo-cgp-builder-mistakes` decides which step a program calls too early, without the compiler. It
asks a context for each fact that it needs. The providers here answer from the compiler, for any
context that holds the compiler's handle. This one lists the bounds that set a type:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_builder_mistakes::{CanListOutputBounds as _, OutputBoundListerComponent};
use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_rustc_builder_mistakes::ReadProjectionClauses;
use cargo_cgp_rustc_testing::{trait_named, with_subject};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        OutputBoundListerComponent: ReadProjectionClauses,
    }
}

let program = "
    pub struct WithConfig;
    pub trait BuildConfig { type Output; }
    pub trait BuildDatabase {}
    pub trait BuildApp {}
    impl<T: BuildConfig<Output = WithConfig> + BuildDatabase> BuildApp for T {}
";

with_subject(program, "Subject = WithConfig", |tcx, output, _| {
    let mut impls = tcx.all_impls(trait_named(tcx, "BuildApp"));
    let bounds = Cx { tcx }.output_bounds(impls.next().expect("the impl"));
    let [(trait_did, on, set)] = bounds[..] else {
        panic!("one bound sets a type");
    };
    assert_eq!(trait_did, trait_named(tcx, "BuildConfig"));
    assert_eq!(on.to_string(), "T");
    assert_eq!(set, output);
});
```

The other provider tells whether `#[cgp_builder]` wrote an impl, by the macro's definition.
The facts that other mistakes ask about too, such as the calls at a place, are in crates of their
own.

`BuilderMistakeReaders` holds the answers to the questions that `cargo-cgp-builder-mistakes`
defines. A context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.builder_mistakes: BuilderMistakeReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
