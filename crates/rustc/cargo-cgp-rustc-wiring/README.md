[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-wiring.svg)](https://crates.io/crates/cargo-cgp-rustc-wiring)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-wiring/badge.svg)](https://docs.rs/cargo-cgp-rustc-wiring)

# cargo-cgp-rustc-wiring

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an entry that a wiring table lacks.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The crate `cargo-cgp-wiring`
decides what a missing entry means and how to add it, without the compiler. It asks a context for
each fact that it needs. The providers here answer from the compiler, for any context that holds the
compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_facts::TyTypeProviderComponent;
use cargo_cgp_rustc_testing::with_subject;
use cargo_cgp_rustc_wiring::SearchRegistrations;
use cargo_cgp_wiring::{CanFindRegisteredPath as _, RegisteredPathFinderComponent};
use cgp::prelude::*;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{Ty, TyCtxt};

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        RegisteredPathFinderComponent: SearchRegistrations,
    }
}

let program = "
    #[cgp_component(Greeter)]
    #[prefix(@shop in DefaultNamespace)]
    pub trait CanGreet { fn greet(&self); }
";

with_subject(program, "Subject = GreeterComponent", |tcx, key, _| {
    let path = with_forced_trimmed_paths!(Cx { tcx }.registered_path(key));
    assert_eq!(path.as_deref(), Some("@shop.GreeterComponent"));
});
```

The other providers recognize a requirement that looks a key up in a table or a namespace, spell a
path, and find how the wiring of a table can write the short name of an abstract type's key. A fact
that other decisions ask as well, such as the entries of a table, has its provider in another crate.

`WiringReaders` holds the answers to the questions that `cargo-cgp-wiring` defines. A context that
joins `DefaultNamespace` wires them all with one entry, `@cargo_cgp.wiring: WiringReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
