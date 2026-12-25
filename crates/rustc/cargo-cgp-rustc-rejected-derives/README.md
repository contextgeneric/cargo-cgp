[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-rejected-derives.svg)](https://crates.io/crates/cargo-cgp-rustc-rejected-derives)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-rejected-derives/badge.svg)](https://docs.rs/cargo-cgp-rustc-rejected-derives)

# cargo-cgp-rustc-rejected-derives

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about an enum that a derive rejects.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `#[derive(CgpData)]` rejects an
enum with a variant that it cannot take apart, and each use of the derived traits then fails as
well. The crate `cargo-cgp-rejected-derives` decides which enum the derive's error is about, without
the compiler. It asks a context for the enums of the program, and the provider here lists them, for
any context that holds the compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::{DefIdTypeProviderComponent, SpanTypeProviderComponent};
use cargo_cgp_rejected_derives::{CanListLocalEnums as _, LocalEnumListerComponent};
use cargo_cgp_rustc_rejected_derives::ScanLocalEnums;
use cargo_cgp_rustc_testing::with_tcx;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        DefIdTypeProviderComponent: UseType<DefId>,
        SpanTypeProviderComponent: UseType<Span>,
        LocalEnumListerComponent: ScanLocalEnums,
    }
}

with_tcx("pub enum Shape { Circle(f64), Rect { width: f64 } }", |tcx| {
    let enums = Cx { tcx }.local_enums();
    let [shape] = &enums[..] else { unreachable!() };
    assert_eq!(tcx.item_name(shape.enum_did).as_str(), "Shape");

    let text = |place| tcx.sess.source_map().span_to_snippet(place).unwrap();
    let variants: Vec<String> = shape.variant_names.iter().map(|&place| text(place)).collect();
    assert_eq!(variants, ["Circle", "Rect"]);
});
```

Each variant comes with the place of its name, since the derive's error is known by the place that
it marks. When a macro takes that name as an argument and writes the rest of the variant itself, the
compiler gives the whole variant as its place.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
