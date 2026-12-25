[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-cause.svg)](https://crates.io/crates/cargo-cgp-cause)
[![Docs.rs](https://docs.rs/cargo-cgp-cause/badge.svg)](https://docs.rs/cargo-cgp-cause)

# cargo-cgp-cause

**The root causes behind a CGP error, and the chains that lead to them, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, gathers them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and one
implementation may depend on another through several steps. When a step deep in such a chain fails,
the compiler can report it once for each way that leads there. `cargo-cgp` states the cause once,
with every way to it. This crate holds the steps of a chain and merges the causes. It works on a
cause of any type, and asks its context the rest, such as whether two causes are the same:

```rust
use cargo_cgp_cause::{
    AnswerNo, CanMergeCauses, CauseReconcilerComponent, ChainNode, DepNode, FixClearerComponent,
    LeafTypeProviderComponent, LeaveUnchanged, Subject, UnimplementedProviderRecognizerComponent,
};
use cgp::prelude::*;

/// A context whose causes are plain sentences.
struct App;

delegate_components! {
    App {
        LeafTypeProviderComponent: UseType<String>,
        [FixClearerComponent, CauseReconcilerComponent]: LeaveUnchanged,
        UnimplementedProviderRecognizerComponent: AnswerNo,
    }
}

let missing = "missing field `height` on `Rectangle`".to_owned();
let causes = App.from_sub_chains(["CanCalculateArea", "CanDescribe"].map(|trait_name| {
    let step = DepNode::Trait {
        trait_ref: trait_name.to_owned(),
        subject: Subject::Type("Rectangle".to_owned()),
    };
    let path = vec![ChainNode::<App>::Hop(step), ChainNode::<App>::Leaf(missing.clone())];
    (missing.clone(), path)
}));

assert_eq!(causes.len(), 1);
assert_eq!(causes[0].leaf, missing);
assert_eq!(causes[0].paths.len(), 2);
```

The crate also merges the fixes that several causes share into one suggestion.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
