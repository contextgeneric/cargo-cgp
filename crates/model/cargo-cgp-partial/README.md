[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-partial.svg)](https://crates.io/crates/cargo-cgp-partial)
[![Docs.rs](https://docs.rs/cargo-cgp-partial/badge.svg)](https://docs.rs/cargo-cgp-partial)

# cargo-cgp-partial

**A half-built struct or a half-matched enum, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp),
CGP's error toolchain, names it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it can also
build a struct field by field and match an enum variant by variant. In between, the value has a type
that a macro generates, such as `__PartialPerson<IsPresent, IsNothing>`. When a step on such a value
fails, `cargo-cgp` says in words what the value holds. This crate words it:

```rust
use cargo_cgp_partial::{PartialKind, PartialValue};

let builder = PartialValue {
    kind: PartialKind::Builder,
    target: "Person".to_owned(),
    marked: vec!["first_name".to_owned()],
    optional: Vec::new(),
};
assert_eq!(builder.describe(), "the builder of `Person` with `first_name` set");

let extractor = PartialValue {
    kind: PartialKind::Extractor,
    target: "Shape".to_owned(),
    marked: vec!["Circle".to_owned()],
    optional: Vec::new(),
};
assert_eq!(extractor.describe(), "the extractor of `Shape` with `Circle` ruled out");
```

The markers in the generated type say which fields are set, and a decision asks for them through the
trait `CanReadPartial`. The answer lists each field or variant with its `Marker`, and `PartialMembers`
turns such a list into the `PartialValue` above.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
