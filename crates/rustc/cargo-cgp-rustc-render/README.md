[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-render.svg)](https://crates.io/crates/cargo-cgp-rustc-render)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-render/badge.svg)](https://docs.rs/cargo-cgp-rustc-render)

# cargo-cgp-rustc-render

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, writes a type in a
message.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP writes a list of types as
nested pairs, which the compiler prints in full. This crate prints such a type as the macro that a
program writes for it:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_render::render_ty;
use cargo_cgp_rustc_testing::with_subject;
use rustc_middle::ty::print::with_forced_trimmed_paths;

with_subject("", "Subject = Struct! { width: f64, height: f64 }", |tcx, fields, _| {
    let shown = with_forced_trimmed_paths!(render_ty(tcx, fields));
    assert_eq!(shown, "Struct! { width: f64, height: f64 }");
});
```

A list becomes `Product!`, `Sum!`, `Struct!`, or `Enum!`, inside another list or a tuple too. Within
any other type, such as `Vec`, only an empty list is written as its macro, and a longer one keeps
the compiler's form. A type that a call leaves open reads as `_`. Every other type prints as the
compiler prints it, with the paths that the caller has chosen.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
