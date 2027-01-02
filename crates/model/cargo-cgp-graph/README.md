[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-graph.svg)](https://crates.io/crates/cargo-cgp-graph)
[![Docs.rs](https://docs.rs/cargo-cgp-graph/badge.svg)](https://docs.rs/cargo-cgp-graph)

# cargo-cgp-graph

**The chains behind a CGP error, joined into one tree, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, draws them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and one
implementation may depend on another through several steps. When a step deep in such a chain fails,
several chains can lead to the same cause and share steps on the way. This crate joins them into a
graph and draws it as a tree, which shows each shared step once and marks it with `(*)` wherever it
comes up again:

```rust
use std::collections::HashSet;

use cargo_cgp_cause::{
    CauseDescriber, CauseDescriberComponent, ChainNode, DepNode, LeafTypeProviderComponent, Subject,
};
use cargo_cgp_graph::CanDrawGraph;
use cgp::prelude::*;

/// Words a cause that is a sentence already.
#[cgp_impl(new DescribeSentence)]
impl CauseDescriber<String> {
    fn describe_cause(&self, cause: &String) -> String {
        cause.clone()
    }

    fn cause_code(&self, _cause: &String) -> &'static str {
        "CGP-E110"
    }
}

struct App;

delegate_components! {
    App {
        LeafTypeProviderComponent: UseType<String>,
        CauseDescriberComponent: DescribeSentence,
    }
}

let step = |trait_name: &str| {
    ChainNode::<App>::Hop(DepNode::Trait {
        trait_ref: trait_name.to_owned(),
        subject: Subject::Type("Rectangle".to_owned()),
    })
};
let missing = || ChainNode::<App>::Leaf("missing field `height` on `Rectangle`".to_owned());

let graph = App::graph_from_paths(&[
    vec![step("CanDescribe"), step("HasArea"), missing()],
    vec![step("CanPaint"), step("HasArea"), missing()],
]);
assert_eq!(
    App.render_graph(&graph, &mut HashSet::new()),
    "\
├─ [CGP-E104] trait impl `CanDescribe` for `Rectangle`
│ └─ [CGP-E104] trait impl `HasArea` for `Rectangle`
│   └─ [CGP-E110] missing field `height` on `Rectangle`
└─ [CGP-E104] trait impl `CanPaint` for `Rectangle`
  └─ [CGP-E104] trait impl `HasArea` for `Rectangle` (*)"
);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
