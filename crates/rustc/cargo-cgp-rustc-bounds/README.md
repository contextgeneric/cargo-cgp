[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-bounds.svg)](https://crates.io/crates/cargo-cgp-rustc-bounds)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-bounds/badge.svg)](https://docs.rs/cargo-cgp-rustc-bounds)

# cargo-cgp-rustc-bounds

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an ordinary trait bound that is not met.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The crate `cargo-cgp-bounds` words
a bound that a program does not meet, without the compiler. It asks a context for each fact that it
needs. The providers here answer from the compiler, for any context that holds the compiler's
handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_bounds::{BoundPrinterComponent, CanPrintBound as _};
use cargo_cgp_facts::TraitRefTypeProviderComponent;
use cargo_cgp_rustc_bounds::PrintFoldedBound;
use cargo_cgp_rustc_testing::{bound_on, with_subject};
use cgp::prelude::*;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, TyCtxt};

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        BoundPrinterComponent: PrintFoldedBound,
    }
}

with_subject("", "Subject = Vec<Product![]>", |tcx, list, _| {
    let bound = bound_on(tcx, "Copy", [list]);
    let shown = with_forced_trimmed_paths!(Cx { tcx }.print_bound(bound));
    // The compiler's own name for the empty list is `Nil`.
    assert_eq!(shown, "Vec<Product![]>: Copy");
});
```

The other providers serve `UseDyn`, which calls a provider that a field of the context holds. They
read which component and which field a requirement on it is about, and recognize the trait that the
field's value has to implement. One more reads the type that a context chose through `UseType`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
