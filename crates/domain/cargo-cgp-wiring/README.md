[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-wiring.svg)](https://crates.io/crates/cargo-cgp-wiring)
[![Docs.rs](https://docs.rs/cargo-cgp-wiring/badge.svg)](https://docs.rs/cargo-cgp-wiring)

# cargo-cgp-wiring

**The causes of a CGP error that lie in the wiring, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a type
chooses its implementations in a table called its wiring. A trait does not work on a type whose
wiring lacks an entry that the trait needs. `cargo-cgp` then states the missing entry, and says what
to write when the entry's key can be written out. This crate holds those causes with their
sentences, codes, and suggested fixes:

```rust
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cargo_cgp_wiring::{DescribeMissingWiring, HelpMissingWiring, MissingWiring, MissingWiringFix};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribeMissingWiring,
        CauseHelperComponent: HelpMissingWiring,
    }
}

let cause = MissingWiring {
    component: "GreeterComponent".to_owned(),
    owner: "Person".to_owned(),
    abstract_type: None,
    fix: MissingWiringFix::default(),
};

assert_eq!(App.cause_code(&cause), "CGP-E113");
assert_eq!(
    App.describe_cause(&cause),
    "missing wiring for `GreeterComponent` on `Person`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["wire `GreeterComponent` to a provider in the wiring of `Person`"],
);
```

A missing key can belong to an abstract type, which a context binds. The sentence then names the
type instead of its key, and the fix is the `type` statement that binds it.

It also finds what a suggested fix names: a similar key that the program wrote, and the statement
that would route a lookup to entries that nothing reaches. For that, it asks a context about the
program, through the traits of [`cargo-cgp-facts`](https://crates.io/crates/cargo-cgp-facts) and a
few of its own. The compiler side of `cargo-cgp` answers there, so this crate never sees a compiler
type. Each kind of cause is a plain struct, and a context chooses the provider that words it.

`cargo-cgp` asks about each kind of cause in turn. `ClassifyNamespaceLookup` is the case for an
entry that a table which joins a namespace lacks, as
[`cargo-cgp-leaf-case`](https://crates.io/crates/cargo-cgp-leaf-case) describes.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
