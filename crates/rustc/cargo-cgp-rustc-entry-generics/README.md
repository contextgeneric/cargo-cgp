[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-entry-generics.svg)](https://crates.io/crates/cargo-cgp-rustc-entry-generics)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-entry-generics/badge.svg)](https://docs.rs/cargo-cgp-rustc-entry-generics)

# cargo-cgp-rustc-entry-generics

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a generic parameter that a wiring entry never uses.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. An entry of the wiring can be
generic, but its key or one of its bounds must then settle each parameter, apart from a lifetime
that its value does not use. The crate
`cargo-cgp-entry-generics` decides which entry breaks that rule, without the compiler. It asks a
context for each fact that it needs. The providers here answer from the compiler, for any context
that holds the compiler's handle. This one lists the parameters of an entry:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_entry_generics::{CanListImplParams as _, ImplParamListerComponent, ParamKind};
use cargo_cgp_facts::DefIdTypeProviderComponent;
use cargo_cgp_rustc_entry_generics::ReadImplGenerics;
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
        ImplParamListerComponent: ReadImplGenerics,
    }
}

let program = "
    use cgp::prelude::*;
    pub struct Any;
    pub struct App;
    pub struct Row<T, const N: usize>(pub [T; N]);
    delegate_components! { App { <T, const N: usize> Row<T, N>: Any } }
";

with_tcx(program, |tcx| {
    let mut entries = tcx.all_impls(trait_named(tcx, "DelegateComponent"));
    let entry = entries.find(|entry| entry.is_local()).expect("the entry");
    let params = Cx { tcx }.impl_params(entry);
    let found: Vec<_> = params.iter().map(|param| (param.name.as_str(), param.kind)).collect();
    assert_eq!(found, [("T", ParamKind::Type), ("N", ParamKind::Const)]);
});
```

The other providers find the impls that declare a parameter at a place, read the bounds on a
parameter and the bindings that settle one, and list the parameters that a type names. They also put
a type in the place of a parameter, recognize the two traits that every entry implements, and write a
namespace with each type by its own name.

`EntryGenericReaders` holds the answers to the questions that `cargo-cgp-entry-generics` defines. A
context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.entry_generics: EntryGenericReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
