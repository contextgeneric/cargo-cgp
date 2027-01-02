[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-data.svg)](https://crates.io/crates/cargo-cgp-rustc-data)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-data/badge.svg)](https://docs.rs/cargo-cgp-rustc-data)

# cargo-cgp-rustc-data

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a struct that is built field by field or an enum that is taken apart.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP builds a struct field by field
and takes an enum apart variant by variant. The steps need a derive on the type, and most of them
name a field or a variant that the type has. This crate reads what the type declares, so that a
message can name the derive or the variant that was meant:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_data::{derive_applies, similar_variant};
use cargo_cgp_rustc_testing::with_subject;

let program = "pub enum Shape { Circle(f64), Square(f64) }";

with_subject(program, "Subject = Shape", |_, shape, _| {
    assert_eq!(similar_variant(shape, "circle").as_deref(), Some("Circle"));

    // An enum has variants to take out, and no fields to build.
    assert!(derive_applies(shape, "ExtractField"));
    assert!(!derive_applies(shape, "BuildField"));
});
```

A derive applies only to a type that the program itself defines. The decisions are in the crate
`cargo-cgp-data`, which uses no compiler. It asks its context for each fact, and the providers of
this crate answer. They read which operation a requirement is about, which field or variant its tag
names, which state a field has to be in, and which call a program could make instead.

`DataReaders` holds the answers to the questions that `cargo-cgp-data` defines. A context that joins
`DefaultNamespace` wires them all with one entry, `@cargo_cgp.data: DataReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
