[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-providers.svg)](https://crates.io/crates/cargo-cgp-rustc-providers)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-providers/badge.svg)](https://docs.rs/cargo-cgp-rustc-providers)

# cargo-cgp-rustc-providers

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a provider that does not serve its component.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The crate `cargo-cgp-providers`
decides why a wired type provides nothing and what would serve in its place, without the compiler.
It asks a context for each fact that it needs. The providers here answer from the compiler, for any
context that holds the compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_providers::{
    CanReadCoreProvider as _, CoreProvider, CoreProviderReaderComponent,
};
use cargo_cgp_rustc_providers::RecognizeByDefinition;
use cargo_cgp_rustc_testing::with_subject;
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
        CoreProviderReaderComponent: RecognizeByDefinition,
    }
}

let program = "use cgp::core::component::UseDispatch;";
with_subject(program, "Subject = (UseDispatch, u8)", |tcx, types, _| {
    let [dispatch, byte] = types.tuple_fields()[..] else { panic!("two types") };
    let cx = Cx { tcx };
    assert_eq!(cx.core_provider(dispatch), Some(CoreProvider::UseDispatch));
    assert_eq!(cx.core_provider(byte), None);
});
```

The other providers find the types that adapt a provider to a component, the components that a type
does provide, and the arguments that its impls take. They also read what is known of a requirement,
whether a table was wired by an impl that the program wrote, and whether an unmet lookup in a table
is a cause or only a wrong turn of the search. Whether another type would serve in a provider's
place is a question to the trait solver.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
