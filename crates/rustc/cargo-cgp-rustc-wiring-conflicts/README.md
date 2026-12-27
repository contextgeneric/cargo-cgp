[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-wiring-conflicts.svg)](https://crates.io/crates/cargo-cgp-rustc-wiring-conflicts)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-wiring-conflicts/badge.svg)](https://docs.rs/cargo-cgp-rustc-wiring-conflicts)

# cargo-cgp-rustc-wiring-conflicts

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about wiring entries that collide.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The compiler reports two entries
for one key as conflicting impls of a trait that the program never wrote. The crate
`cargo-cgp-wiring-conflicts` decides which entries collide, and how, without the compiler. It asks a
context for each fact that it needs. The providers here answer from the compiler, for any context
that holds the compiler's handle. This one tells whether one entry's key covers another's:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};
use cargo_cgp_rustc_wiring_conflicts::CompareKeysByUnifying;
use cargo_cgp_wiring_conflicts::{CanCompareKeys as _, ConflictSide, KeyComparerComponent};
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
        KeyComparerComponent: CompareKeysByUnifying,
    }
}

let program = "
    use cgp::prelude::*;
    pub struct Any;
    pub struct First;
    pub struct Second;
    delegate_components! { First { <T> Vec<T>: Any } }
    delegate_components! { Second { Vec<u8>: Any } }
";

with_tcx(program, |tcx| {
    let entries = tcx.all_impls(trait_named(tcx, "DelegateComponent"));
    let sides: Vec<_> = entries
        .filter(|entry| entry.is_local())
        .map(|impl_did| ConflictSide::<Cx<'_>> {
            impl_did,
            key: tcx.impl_trait_ref(impl_did).skip_binder().args.type_at(1),
        })
        .collect();
    let [every_vec, one_vec] = &sides[..] else { unreachable!() };

    let cx = Cx { tcx };
    assert!(cx.covers_key(every_vec, one_vec));
    assert!(!cx.covers_key(one_vec, every_vec));
});
```

The other providers of this kind tell whether two impls overlap and whether an error comes from the
macro call that wrote an impl. They also recognize the trait that stands beside every entry, and
write a namespace as the program names it.

The rest answer for an error of the orphan rule, which rejects the registration of another crate's
key in another crate's namespace. They list the registrations that it can be about, tell which
construct wrote one, and recognize the code of CGP's macros whose names start with `cgp_`.

`WiringConflictReaders` holds the answers to the questions that `cargo-cgp-wiring-conflicts`
defines. A context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.wiring_conflicts: WiringConflictReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
