[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-getters.svg)](https://crates.io/crates/cargo-cgp-rustc-getters)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-getters/badge.svg)](https://docs.rs/cargo-cgp-rustc-getters)

# cargo-cgp-rustc-getters

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a getter that returns its field by value.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A getter trait reads a field from
any type that has it, and a getter that returns the field by value copies it. The crate
`cargo-cgp-getters` decides which getter a missing `Copy` is about, without the compiler. It asks a
context for each fact that it needs. The providers here answer from the compiler, for any context
that holds the compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_getters::{CanListMethodParams as _, MethodParamListerComponent};
use cargo_cgp_rustc_getters::ReadParamsOfSignature;
use cargo_cgp_rustc_testing::{definition_of, with_tcx};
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
        DefIdTypeProviderComponent: UseType<DefId>,
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        MethodParamListerComponent: ReadParamsOfSignature,
    }
}

with_tcx("pub trait HasName { fn name(&mut self) -> String; }", |tcx| {
    let params = Cx { tcx }.method_params(definition_of(tcx, "HasName::name"));
    assert_eq!(params[0].name, "self");
    assert_eq!(params[0].ty.to_string(), "&mut Self");
    assert!(params[0].is_mut_ref);
});
```

`ReadCopyCallsFromHir` lists the getters behind the place of an error. The macro writes a call of
CGP's `copy_value` for each getter that returns a value, so the provider looks for those calls and
gives the methods around them. `ReadParamsOfSignature` gives a method's parameters as its trait
declares them. `AskSolverForReturn` says whether a returned type is `Copy`, or with which bounds on
the trait it would be. `GetterReaders` holds all three, so a context that joins `DefaultNamespace`
wires them with one entry, `@cargo_cgp.getters: GetterReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
