[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-dispatch-overlaps.svg)](https://crates.io/crates/cargo-cgp-rustc-dispatch-overlaps)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-dispatch-overlaps/badge.svg)](https://docs.rs/cargo-cgp-rustc-dispatch-overlaps)

# cargo-cgp-rustc-dispatch-overlaps

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an impl that overlaps a dispatched trait.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `#[cgp_auto_dispatch]` implements
a trait for every enum whose variants can be taken apart, and an impl by hand can overlap that one.
The crate `cargo-cgp-dispatch-overlaps` decides which of two impls is the macro's, without the
compiler. It asks a context for what tells them apart, and the provider here answers, for any
context that holds the compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_dispatch_overlaps::{CanRecognizeWalkBound as _, WalkBoundRecognizerComponent};
use cargo_cgp_facts::DefIdTypeProviderComponent;
use cargo_cgp_rustc_dispatch_overlaps::ReadWalkClauses;
use cargo_cgp_rustc_testing::{trait_named, with_tcx};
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
        WalkBoundRecognizerComponent: ReadWalkClauses,
    }
}

let program = "
    use cgp::prelude::*;
    pub struct Circle;
    #[cgp_auto_dispatch]
    pub trait HasArea { fn area(&self) -> f64; }
    impl HasArea for Circle { fn area(&self) -> f64 { 3.0 } }
";

with_tcx(program, |tcx| {
    let impls: Vec<DefId> = tcx.all_impls(trait_named(tcx, "HasArea")).collect();
    assert_eq!(impls.len(), 2);
    for found in impls {
        let is_for_circle = tcx.type_of(found).skip_binder().is_adt();
        assert_eq!(Cx { tcx }.has_walk_bound(found), !is_for_circle);
    }
});
```

The macro writes a hidden trait that tries the variants one after the other, and its own impl has a
bound on that trait. The macro writes one for each method, so the impl for a trait without a method
has no such bound.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
