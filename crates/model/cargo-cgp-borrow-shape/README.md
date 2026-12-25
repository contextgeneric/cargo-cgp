[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-borrow-shape.svg)](https://crates.io/crates/cargo-cgp-borrow-shape)
[![Docs.rs](https://docs.rs/cargo-cgp-borrow-shape/badge.svg)](https://docs.rs/cargo-cgp-borrow-shape)

# cargo-cgp-borrow-shape

**How to borrow a field that cannot be copied, as the fixes of
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, write it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a function
can take its arguments from the fields of the type that it runs on. An argument that takes such a
field by value needs a field that is `Copy`, and so does a generated getter that returns one by
value. For any other field, `cargo-cgp` suggests borrowing it instead, and this crate gives the type
that the argument or the getter's return then has:

```rust
use cargo_cgp_borrow_shape::{BorrowShape, borrowed_type};

assert_eq!(borrowed_type(BorrowShape::Str, "String"), "&str");
assert_eq!(borrowed_type(BorrowShape::OptionStr, "Option<String>"), "Option<&str>");
assert_eq!(borrowed_type(BorrowShape::Ref, "Config"), "&Config");
```

`cargo-cgp` picks the shape itself, since only the compiler knows whether a type is a `String`.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
