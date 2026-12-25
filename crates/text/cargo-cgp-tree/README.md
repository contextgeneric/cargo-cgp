[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-tree.svg)](https://crates.io/crates/cargo-cgp-tree)
[![Docs.rs](https://docs.rs/cargo-cgp-tree/badge.svg)](https://docs.rs/cargo-cgp-tree)

# cargo-cgp-tree

**The dependency trees in the errors of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's
error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and one
implementation may depend on another through several steps. When a step deep in such a chain fails,
`cargo-cgp` shows the way from your code to the cause. This crate draws that chain as a tree:

```rust
use cargo_cgp_tree::{DependencyTree, render_dependency_tree};

let chain = DependencyTree::node(
    "consumer trait impl `CanCalculateArea` for context `Rectangle`",
    vec![DependencyTree::node(
        "provider trait impl `AreaCalculator` with context `Rectangle` for provider `RectangleArea`",
        vec![DependencyTree::leaf("missing field `height` on `Rectangle`")],
    )],
);

assert_eq!(
    render_dependency_tree(&chain),
    "\
consumer trait impl `CanCalculateArea` for context `Rectangle`
└─ provider trait impl `AreaCalculator` with context `Rectangle` for provider `RectangleArea`
  └─ missing field `height` on `Rectangle`"
);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
