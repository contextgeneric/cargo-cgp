[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-undeclared-requirements.svg)](https://crates.io/crates/cargo-cgp-rustc-undeclared-requirements)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-undeclared-requirements/badge.svg)](https://docs.rs/cargo-cgp-rustc-undeclared-requirements)

# cargo-cgp-rustc-undeclared-requirements

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a requirement that a definition does not declare.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. An implementation has to declare
what its component requires, and to import each abstract type that it names. The crate
`cargo-cgp-undeclared-requirements` decides which declaration is missing, without the compiler. It
asks a context for each fact that it needs. The providers here answer from the compiler, for any
context that holds the compiler's handle. This one finds the traits that declare a type of a given
name:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::DefIdTypeProviderComponent;
use cargo_cgp_rustc_testing::{definition_of, with_tcx};
use cargo_cgp_rustc_undeclared_requirements::SearchTraits;
use cargo_cgp_undeclared_requirements::{CanSearchTraits as _, TraitSearcherComponent};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::DefId;

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        DefIdTypeProviderComponent: UseType<DefId>,
        TraitSearcherComponent: SearchTraits,
    }
}

let program = "
    use cgp::prelude::*;
    #[cgp_type]
    pub trait HasColorType { type Color; }
";

with_tcx(program, |tcx| {
    let found = Cx { tcx }.traits_with_type("Color");
    assert!(found.contains(&definition_of(tcx, "HasColorType")));
});
```

The other providers list the implementations of a program with their places, what a component
requires of one, and the items of a trait. The compiler reports an unimported type while it still
works out the definition around it. The providers that this decision asks therefore read the
program's source and other definitions alone.

The crate also has a pass over the errors that wait in the buffer once every name has been looked
up. It corrects the compiler's advice on an import that misspells a type.

`UndeclaredRequirementReaders` holds the answers to the questions that
`cargo-cgp-undeclared-requirements` defines. A context that joins `DefaultNamespace` wires them all
with one entry, `@cargo_cgp.undeclared_requirements: UndeclaredRequirementReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
