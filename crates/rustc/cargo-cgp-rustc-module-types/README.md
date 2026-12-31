[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-module-types.svg)](https://crates.io/crates/cargo-cgp-rustc-module-types)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-module-types/badge.svg)](https://docs.rs/cargo-cgp-rustc-module-types)

# cargo-cgp-rustc-module-types

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about the types of a `#[cgp_module]`.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in using them gives. `#[cgp_module]` writes a struct
`Amount` of the module `transfers` as an inner `transfers_types::Amount<Quantity>`, an alias
`Amount<Context>`, and an associated type of the module's trait, and an error can name any of the
three. The crate `cargo-cgp-module-types` has the questions that tell that they are one type. The
providers here answer them for any context that holds the compiler's handle:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_module_types::{CanListModuleTypes as _, ModuleTypeListerComponent};
use cargo_cgp_rustc_module_types::ScanModuleTraits;
use cargo_cgp_rustc_testing::with_tcx;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        ModuleTypeListerComponent: ScanModuleTraits,
    }
}

let program = "
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasQuantityType { type Quantity; }

    #[cgp_module]
    #[use_type(HasQuantityType.Quantity)]
    pub mod transfers {
        use super::HasQuantityType;
        pub struct Amount { pub quantity: Quantity }
    }
";

with_tcx(program, |tcx| {
    let types = Cx { tcx }.module_types();
    let [amount] = &types[..] else { unreachable!() };
    assert_eq!(amount.name, "Amount");
    assert_eq!(amount.trait_path, "transfers::Transfers");
    assert_eq!(amount.inner_path, "transfers::transfers_types::Amount");
});
```

`ScanModuleTraits` starts from the traits, since the compiler lists those of every crate, so it also
finds the types of a module in a dependency. `ReadAliasOfModule` recognizes the alias of a type.
Both know what the macro wrote by the macro's own definition. So they hold under a renaming import,
and an alias that a program writes itself over an abstract type does not count.

`ReadAliasPaths` finds the path at a place that names an alias without its context, with the
contexts that the signature around it gives. `ReadImplHeader` reads which type parameter is the
context of the definition around a place, and which others it has.

`ModuleTypeReaders` holds the answers to the questions that `cargo-cgp-module-types` defines. A
context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.module_types: ModuleTypeReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
