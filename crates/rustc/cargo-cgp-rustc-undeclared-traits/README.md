[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-undeclared-traits.svg)](https://crates.io/crates/cargo-cgp-rustc-undeclared-traits)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-undeclared-traits/badge.svg)](https://docs.rs/cargo-cgp-rustc-undeclared-traits)

# cargo-cgp-rustc-undeclared-traits

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a trait that code uses without declaring it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. An implementation declares the
traits that it needs from the type it runs on. The crate `cargo-cgp-undeclared-traits` decides which
declaration a failing call lacks, without the compiler. It asks a context for each fact that it
needs. The providers here answer from the compiler, for any context that holds the compiler's
handle. This one writes the missing bound:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_rustc_testing::{trait_named, with_subject};
use cargo_cgp_rustc_undeclared_traits::PrintTraitRefTrimmed;
use cargo_cgp_undeclared_traits::{CanPrintTraitBound as _, TraitBoundPrinterComponent};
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
        TraitBoundPrinterComponent: PrintTraitRefTrimmed,
    }
}

let program = "
    pub mod shapes { pub struct Circle; }
    pub trait CanScale<Shape, Factor> {}
";

with_subject(program, "Subject = shapes::Circle", |tcx, circle, _| {
    let scale = trait_named(tcx, "CanScale");
    let bound = Cx { tcx }.print_trait_bound(scale, None, &[Some(circle), None]);
    assert_eq!(bound, "CanScale<Circle, Factor>");
});
```

An argument that the call does not fix stands by the name of its parameter, for the reader to
replace. The second argument of the method gives another name for the trait, such as the one that
the program imports it by.

The other providers read what the receiver of a call is declared with, which arguments a call fixes,
which traits have a function of a name, and whether one of them is in scope at the call. They also
find an impl's own parameter, tell whether a type holds it, and recognize a blanket trait, such as
that of a `#[cgp_fn]`. All of them work without the compiler's type check, which has failed on the
call.

`UndeclaredTraitReaders` holds the answers to the questions that `cargo-cgp-undeclared-traits`
defines. A context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.undeclared_traits: UndeclaredTraitReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
