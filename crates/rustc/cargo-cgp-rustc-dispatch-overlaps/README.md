[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-dispatch-overlaps.svg)](https://crates.io/crates/cargo-cgp-rustc-dispatch-overlaps)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-dispatch-overlaps/badge.svg)](https://docs.rs/cargo-cgp-rustc-dispatch-overlaps)

# cargo-cgp-rustc-dispatch-overlaps

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an impl that overlaps a dispatched trait.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `#[cgp_auto_dispatch]` implements
a trait for every enum whose variants can be taken apart, and an impl by hand can overlap that one.
The crate `cargo-cgp-dispatch-overlaps` decides which of two impls is the macro's, without the
compiler. It asks a context for what tells them apart, and the providers here answer, for any
context that holds the compiler's handle. This one knows the macro's impl:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizerComponent, CanRecognizeAutoDispatchImpl as _,
};
use cargo_cgp_facts::DefIdTypeProviderComponent;
use cargo_cgp_rustc_dispatch_overlaps::RecognizeAutoDispatchExpansion;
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
        AutoDispatchImplRecognizerComponent: RecognizeAutoDispatchExpansion,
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
        assert_eq!(Cx { tcx }.is_auto_dispatch_impl(found), !is_for_circle);
    }
});
```

The macro is known by its definition, so the answer holds under a renamed import, and an impl of the
program never counts, whatever its bounds name.

Another provider tells a built-in type, such as a number or a tuple, from one that a crate defines.

`DispatchOverlapReaders` holds the answers to the questions that `cargo-cgp-dispatch-overlaps`
defines. A context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.dispatch_overlaps: DispatchOverlapReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
