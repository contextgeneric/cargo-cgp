[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-fields.svg)](https://crates.io/crates/cargo-cgp-fields)
[![Docs.rs](https://docs.rs/cargo-cgp-fields/badge.svg)](https://docs.rs/cargo-cgp-fields)

# cargo-cgp-fields

**The causes of a CGP error that lie in a struct's field, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and an
implementation can read the fields that it needs from the type that it runs on. When the type lacks
such a field, `cargo-cgp` names the field and the struct to add it to. This crate holds the causes
that are a missing field, an underived one, one of the wrong type, or one that cannot be copied,
with their sentences, codes, and suggested fixes:

```rust
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cargo_cgp_fields::{DescribeField, Field, FieldFix, FieldIssue, FieldTyText, HelpField};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribeField,
        CauseHelperComponent: HelpField,
    }
}

let cause = Field {
    name: "height".to_owned(),
    owner: "Rectangle".to_owned(),
    issue: FieldIssue::Missing,
    fix: FieldFix {
        confirmed: true,
        ty: Some(FieldTyText::Writable("f64".to_owned())),
        ..FieldFix::default()
    },
};

assert_eq!(App.cause_code(&cause), "CGP-E110");
assert_eq!(
    App.describe_cause(&cause),
    "missing field `height` on `Rectangle`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["add the field `height: f64` to `Rectangle`"],
);
```

It also finds the causes in a requirement on a field. `CanNameFieldCause` tells a field that is
missing from one that lacks its derive and from one of another type, and gathers what the suggested
fixes can name, such as the field's type. `CanNameCopiedField` and `CanNameCopiedFieldMismatch` do
the same for a field that a function takes by value. `CanTellReadSource` tells whether the function
reads it from its context or from another argument, which the suggested fix depends on, and
`CanNameReadAs` names the abstract type that it reads the field as. Each asks its context for the
facts about the program that it needs, such as which fields a struct declares. The compiler side of
`cargo-cgp` answers them, so this crate never sees a compiler type. Each kind of cause is a plain
struct, and a context chooses the provider that words it.

`cargo-cgp` asks about each kind of cause in turn, by a list of cases that
[`cargo-cgp-leaf-case`](https://crates.io/crates/cargo-cgp-leaf-case) describes. `ClassifyField` is
the case for a requirement on a field, and `ClassifyCopiedField` the one for a field of another type
that a function takes by value. A field that a function takes by value and whose type is not `Copy`
has no case, since it shows in what the impl of the read lacks. `FindCopiedFieldNotCopy` finds it.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
