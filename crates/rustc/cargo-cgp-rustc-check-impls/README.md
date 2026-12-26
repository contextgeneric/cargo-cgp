[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-check-impls.svg)](https://crates.io/crates/cargo-cgp-rustc-check-impls)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-check-impls/badge.svg)](https://docs.rs/cargo-cgp-rustc-check-impls)

# cargo-cgp-rustc-check-impls

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the check that
failed.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `check_components!` asks the
compiler whether a context can use a component, through a trait of its own with an impl for each
entry. When the check fails, the compiler points at the entry. This crate finds the impl there, with
what it asserts:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_check_impls::{
    can_use_component_supertrait, check_impls_at, impl_self_ty_span,
};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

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
    // The macro names its trait after the context.
    let check = tcx.all_impls(trait_named(tcx, "__CheckApp")).next().expect("a check");
    let entry = impl_self_ty_span(tcx, check).expect("an impl of this crate");

    let found = check_impls_at(tcx, entry, can_use_component_supertrait).next();
    assert_eq!(found.map(|found| found.impl_did), Some(check));
});
```

The caller chooses which traits count as a check's by the supertrait that it looks for.
`can_use_component_supertrait` finds the one that `check_components!` writes for a context, and
`provider_check_supertrait` the one that it writes for a table with `#[check_providers]`. A trait
that a program writes by hand with the same supertrait counts as well. Only an impl of the program
itself has a place.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
