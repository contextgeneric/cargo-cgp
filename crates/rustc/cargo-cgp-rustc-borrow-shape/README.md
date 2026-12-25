[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-borrow-shape.svg)](https://crates.io/crates/cargo-cgp-rustc-borrow-shape)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-borrow-shape/badge.svg)](https://docs.rs/cargo-cgp-rustc-borrow-shape)

# cargo-cgp-rustc-borrow-shape

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, decides which
borrowed form of a type a fix writes.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A CGP function can take a field of
its context as an argument. An argument by value copies the field unless the program asks for a
clone, so its type has to be `Copy`, and one fix for another type is to borrow it. This crate tells
which form the borrow takes:

```rust
#![feature(rustc_private)]

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_rustc_borrow_shape::borrow_shape;
use cargo_cgp_rustc_testing::with_subject;

for (ty, form) in [
    ("String", BorrowShape::Str),
    ("Option<String>", BorrowShape::OptionStr),
    ("Vec<u8>", BorrowShape::Ref),
] {
    with_subject("", &format!("Subject = {ty}"), |tcx, ty, _| {
        assert_eq!(borrow_shape(tcx, ty), form);
    });
}
```

`BorrowShape::Str` stands for `&str`, `OptionStr` for `Option<&str>`, and `Ref` for a plain
reference to the type. Only the standard library's `String` and `Option` count, and not a type of
the program with either name.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
