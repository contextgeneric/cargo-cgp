[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-data.svg)](https://crates.io/crates/cargo-cgp-data)
[![Docs.rs](https://docs.rs/cargo-cgp-data/badge.svg)](https://docs.rs/cargo-cgp-data)

# cargo-cgp-data

**The causes of a CGP error that lie in extensible data, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it can also
build a struct field by field and match an enum variant by variant. An operation on such a value can
fail because a field is not set yet, or because the enum lacks a variant. `cargo-cgp` then names the
field or the variant. This crate holds these and the other causes in the state of such a value, in
an enum's variants, or in a missing derive, with their sentences, codes, and suggested fixes:

```rust
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cargo_cgp_data::{DescribeMissingVariant, HelpMissingVariant, MissingVariant};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribeMissingVariant,
        CauseHelperComponent: HelpMissingVariant,
    }
}

let cause = MissingVariant {
    name: "circle".to_owned(),
    owner: "Shape".to_owned(),
    similar: Some("Circle".to_owned()),
};

assert_eq!(App.cause_code(&cause), "CGP-E120");
assert_eq!(
    App.describe_cause(&cause),
    "missing variant `circle` on `Shape`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["a similar variant exists on `Shape`: `Circle`"],
);
```

It also finds the cause in a requirement on extensible data. The type of a half-built struct or a
half-matched enum records which fields are set and which variants are left. `CanNameDataCause` reads
these states and names the field or the variant that an operation finds in the wrong one, or the
derive that a type lacks. `CanNameUnknownField` names a field that an operation sets, takes, or
reads although the struct has none of that name. `CanNameUnsetRead` names a field that is read
before it is set, or while the builder holds it as optional. Each asks its context for the facts
about the program that it needs, such as which builder steps set a field. The compiler side of
`cargo-cgp` answers them, so this crate never sees a compiler type. Each kind of cause is a plain
struct, and a context chooses the provider that words it.

`cargo-cgp` asks about each kind of cause in turn, by a list of cases that
[`cargo-cgp-leaf-case`](https://crates.io/crates/cargo-cgp-leaf-case) describes.
`ClassifyDataBound`, `ClassifyUnknownField`, and `ClassifyUnsetField` are the cases that ask these
three traits.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
