[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-shape.svg)](https://crates.io/crates/cargo-cgp-shape)
[![Docs.rs](https://docs.rs/cargo-cgp-shape/badge.svg)](https://docs.rs/cargo-cgp-shape)

# cargo-cgp-shape

**The `Struct!` and `Enum!` spellings that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's
error toolchain, gives a list of fields.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it
describes the fields of a struct or the variants of an enum as a type-level list. The compiler
prints such a list in full, while CGP's `Struct!` and `Enum!` macros write it as the body of a
declaration. This crate gives a list that spelling, from names and types that are already text:

```rust
use cargo_cgp_shape::{ShapeTag, render_enum_shape, render_struct_shape};

let name = |name: &str| ShapeTag::Name(name.to_owned());

let fields = [(name("width"), "f64".to_owned()), (name("type"), "u8".to_owned())];
let shape = render_struct_shape(&fields);
assert_eq!(shape.as_deref(), Some("Struct! { width: f64, r#type: u8 }"));

let variants = [(name("Empty"), None), (name("Circle"), Some("f64".to_owned()))];
let shape = render_enum_shape(&variants);
assert_eq!(shape.as_deref(), Some("Enum! { Empty, Circle(f64) }"));

// `Struct!` names fields or numbers them from 0, so this list has no such spelling.
assert_eq!(render_struct_shape(&[(ShapeTag::Index(1), "u8".to_owned())]), None);
```

A list without an exact spelling gets `None`, and the caller then keeps the plain `Product!` or
`Sum!` form.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
