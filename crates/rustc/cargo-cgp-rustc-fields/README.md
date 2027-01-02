[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-fields.svg)](https://crates.io/crates/cargo-cgp-rustc-fields)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-fields/badge.svg)](https://docs.rs/cargo-cgp-rustc-fields)

# cargo-cgp-rustc-fields

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a field that a provider needs.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A provider takes a value from a
field of its context by the field's name. This crate reads what the context declares, so that a
message can tell a missing field from a misspelled one or from one of another type:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_fields::{field_type, similar_field};
use cargo_cgp_rustc_testing::with_subject;

let program = "pub struct Rectangle { pub width: f64, pub height: f64 }";

with_subject(program, "Subject = Rectangle", |tcx, rectangle, _| {
    let width = field_type(tcx, rectangle, "width").expect("a field");
    assert_eq!(width.to_string(), "f64");

    assert_eq!(field_type(tcx, rectangle, "heigth"), None);
    assert_eq!(similar_field(rectangle, "heigth").as_deref(), Some("height"));
});
```

Only a struct has fields that a provider can take. A field of a tuple struct goes by its position,
as `tuple_index_tag` spells it.
`required_field_type` reads which type the provider needs the field to have.

The decisions themselves are in the crate `cargo-cgp-fields`, which uses no compiler. It asks its
context for each fact, and the providers of this crate answer. Some of them have no function of
their own, such as those that tell whether a requirement is about a field, what a context
dereferences to, and whether a value that is read by copy could be cloned instead.

`FieldReaders` holds the answers to the questions that `cargo-cgp-fields` defines. A context that
joins `DefaultNamespace` wires them all with one entry, `@cargo_cgp.fields: FieldReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
