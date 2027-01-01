[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-overflow.svg)](https://crates.io/crates/cargo-cgp-rustc-overflow)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-overflow/badge.svg)](https://docs.rs/cargo-cgp-rustc-overflow)

# cargo-cgp-rustc-overflow

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds why the
compiler gave up on a requirement.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. Wiring can need itself again, or a
larger type each time, and the compiler then reports only that it stopped. This crate finds the
requirement that the report is about and walks from it until the reason shows:

```rust
#![feature(rustc_private)]

extern crate rustc_data_structures;
extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_facts::{
    DefIdTypeProviderComponent, ObligationTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_overflow::{
    CanExplainOverflow as _, OverflowExplainerComponent, WalkFromCaret,
};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};
use cargo_cgp_rustc_walk::WalkOverflow;
use cargo_cgp_walk::FingerprintTypeProviderComponent;
use cargo_cgp_wiring_overflow::{OverflowExplanation, OverflowReason, WiringOverflow};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_middle::ty::{PolyTraitClause, Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// A context whose walk always comes back to where it started.
#[derive(HasField)]
struct Loops<'tcx> {
    tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Loops<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        ObligationTypeProviderComponent: UseType<PolyTraitClause<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        LeafTypeProviderComponent: UseType<Leaf>,
        FingerprintTypeProviderComponent: UseType<Fingerprint>,
        OverflowExplainerComponent: WalkFromCaret,
    }
}

impl<'tcx> WalkOverflow<'tcx> for Loops<'tcx> {
    fn walk_overflow(
        &self,
        _from: PolyTraitClause<'tcx>,
        _context: Ty<'tcx>,
    ) -> Option<OverflowReason> {
        Some(OverflowReason::NeverResolves(WiringOverflow::Cycle { closing: None }))
    }
}

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_impl(new GreetHello)]
    impl Greeter { fn greet(&self) {} }
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHello } }
    check_components! { App { GreeterComponent } }
";

with_tcx(program, |tcx| {
    let check = tcx.all_impls(trait_named(tcx, "__CheckApp")).next().expect("the entry's impl");
    let entry = impl_self_ty_span(tcx, check).expect("the place of the entry");
    let message = "App: CanUseComponent<GreeterComponent>";
    let explanation = Loops { tcx }.explain_overflow(entry, message);
    let cycle = OverflowExplanation::Endless {
        overflow: WiringOverflow::Cycle { closing: None },
        consumer: Some("CanGreet".to_owned()),
    };
    assert_eq!(explanation, Some(cycle));
});
```

At a check, the requirement is that of the entry, which the message chooses where a check lists
providers. Anywhere else, it is the one that the compiler's message names, which `named_obligation`
finds among the traits and the contexts of the program. A trait with parameters, or an instance of a
generic context, also needs a method call at the caret to settle it. A walk that ends at a type with
an error of its own shows that the overflow only follows from that error. A walk that finds a cause,
such as a missing field, gives no reason for the overflow.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
