[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-dispatch-walks.svg)](https://crates.io/crates/cargo-cgp-rustc-dispatch-walks)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-dispatch-walks/badge.svg)](https://docs.rs/cargo-cgp-rustc-dispatch-walks)

# cargo-cgp-rustc-dispatch-walks

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, recognizes a call
that CGP sends to the variants of an enum.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `#[cgp_auto_dispatch]` and
`#[derive_dispatch]` send a method call on an enum to the value that its variant holds. They write a
hidden trait for each method, which tries one variant after the other, and an error can name that
trait. This crate finds the method again:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_dispatch_walks::{dispatch_walk_method, is_auto_dispatch_trait};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_auto_dispatch]
    pub trait HasArea { fn area(&self) -> f64; }
";

with_tcx(program, |tcx| {
    assert!(is_auto_dispatch_trait(tcx, trait_named(tcx, "HasArea")));

    let walk = trait_named(tcx, "__CgpDispatchWalk__HasArea__area");
    assert_eq!(dispatch_walk_method(tcx, walk).as_deref(), Some("area"));
});
```

The name alone does not make a trait a walk. It must also have the impls that the macros write over
CGP's own types. `bounds_dispatch_walk` asks whether an impl has a bound on such a trait, which
tells the impl that starts a walk. `dispatch_step_payload` gives the variant that a step tries, with
the type that it holds.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
