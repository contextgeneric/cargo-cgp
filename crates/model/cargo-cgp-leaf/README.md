[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-leaf.svg)](https://crates.io/crates/cargo-cgp-leaf)
[![Docs.rs](https://docs.rs/cargo-cgp-leaf/badge.svg)](https://docs.rs/cargo-cgp-leaf)

# cargo-cgp-leaf

**A wiring failure as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
recovers it: its class, and every root cause as one enum.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and one mistake
in the wiring can make many traits fail. `cargo-cgp` finds what each failure comes down to, such as
a field that a struct lacks or a component that a context does not wire. The crate of each domain,
such as `cargo-cgp-fields`, holds the causes of one kind. This crate joins them into the enum
`Leaf`, and answers the few questions that concern only one kind of cause for the whole enum. It
also holds the model of a whole failure, `Resolved`: the traits that fail and what kind they are,
the type they fail for, and the causes. Several fields that one struct does not derive are one
mistake, so they become one cause:

```rust
use cargo_cgp_cause::Cause;
use cargo_cgp_fields::{Field, FieldFix, FieldIssue, UnderivedFields};
use cargo_cgp_leaf::{Leaf, RealLeaf, coalesce_underived_fields};

let underived = |name: &str| Cause::<RealLeaf> {
    leaf: Leaf::Field(Field {
        name: name.to_owned(),
        owner: "Rectangle".to_owned(),
        issue: FieldIssue::Present,
        fix: FieldFix::default(),
    }),
    paths: Vec::new(),
};

let causes = coalesce_underived_fields(&[underived("width"), underived("height")]);

assert_eq!(causes.len(), 1);
assert_eq!(
    causes[0].leaf,
    Leaf::UnderivedFields(UnderivedFields {
        names: vec!["width".to_owned(), "height".to_owned()],
        owner: "Rectangle".to_owned(),
    }),
);
```

The crate also decides whether a failure only follows from a data derive that rejected an enum's
variant, and leaves out the read of a field by value that a bound of its abstract type explains. It
words none of the causes: a context does that, and this crate never sees a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
