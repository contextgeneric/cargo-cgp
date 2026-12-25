[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-blanket-traits.svg)](https://crates.io/crates/cargo-cgp-rustc-blanket-traits)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-blanket-traits/badge.svg)](https://docs.rs/cargo-cgp-rustc-blanket-traits)

# cargo-cgp-rustc-blanket-traits

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, tells a trait that
CGP implements for every context from an ordinary one.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `#[cgp_fn]` turns a function into
a trait with one impl, which holds for every context that meets its requirements. Rust programs have
such impls without CGP too, as `ToString` does. This crate takes a trait for one of CGP's only when
the requirements of the impl lead to CGP:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_blanket_traits::is_blanket_trait;
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_fn]
    pub fn greeting(&self, #[implicit] name: &str) -> String { name.to_owned() }
    pub trait Plain {}
    impl<T: Clone> Plain for T {}
";

with_tcx(program, |tcx| {
    assert!(is_blanket_trait(tcx, trait_named(tcx, "Greeting")));
    assert!(!is_blanket_trait(tcx, trait_named(tcx, "Plain")));
});
```

A requirement leads to CGP when its trait is defined by one of CGP's crates, is a component's, or is
another trait of this kind, which is followed for a few steps. So a function that reads no field and
uses nothing of CGP is not recognized. The two traits of a component count as well, and a caller
that treats them apart asks about them first. A trait of CGP's own crates never counts.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
