[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-bodies.svg)](https://crates.io/crates/cargo-cgp-rustc-bodies)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-bodies/badge.svg)](https://docs.rs/cargo-cgp-rustc-bodies)

# cargo-cgp-rustc-bodies

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the call that
an error is about.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The compiler reports a failed call
by its place in the source. This crate goes through the bodies of the program's functions and
constants, and finds what stands there:

```rust
#![feature(rustc_private)]

extern crate rustc_hir;

use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_hir::ExprKind;

with_tcx("pub fn size(text: &str) -> usize { text.trim().len() }", |tcx| {
    let called: Vec<_> = local_body_exprs(tcx)
        .filter_map(|expr| match expr.kind {
            ExprKind::MethodCall(method, ..) => Some(method.ident.to_string()),
            _ => None,
        })
        .collect();
    // An expression comes before those inside it.
    assert_eq!(called, ["len", "trim"]);
});
```

`calls_at` keeps the calls whose method or function name is at a place, as `context.greet()` and
`Greeter::greet()` have one. It also finds a function that is passed on through its type, as in
`map(Greeter::greet)`. A call of a function by its plain path is none of them. Several calls can
share a place, since a macro of the program can write them all.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
