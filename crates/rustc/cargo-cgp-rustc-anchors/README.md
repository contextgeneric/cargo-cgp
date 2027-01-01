[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-anchors.svg)](https://crates.io/crates/cargo-cgp-rustc-anchors)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-anchors/badge.svg)](https://docs.rs/cargo-cgp-rustc-anchors)

# cargo-cgp-rustc-anchors

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, tries one way after
another to find the failure behind a diagnostic.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. It first has to find which
requirement of the wiring failed, and a diagnostic can show that in many ways. The tool has a part
for each, which it calls an anchor. This crate declares what an anchor reads and what it says of
itself, and tries a list of them in order:

```rust
#![feature(rustc_private)]

extern crate rustc_span;

use cargo_cgp_cause::Causes;
use cargo_cgp_leaf::{ConsumerFailure, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_anchors::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, FailureResolver,
    GatedAnchors, HasAnchorRule, unmet_obligation,
};
use cgp::prelude::*;
use rustc_span::DUMMY_SP;

/// Reads the name of a context off the diagnostic's message.
#[cgp_impl(new ReadMessage)]
impl AnchorResolver {
    fn resolve_anchor(&self, input: &AnchorInput<'_>) -> Option<Resolved> {
        Some(Resolved {
            context: input.message?.to_owned(),
            consumers: Vec::new(),
            class: ResolvedClass::Consumer(ConsumerFailure),
            subject_is_context: true,
            causes: Causes::<RealLeaf>::default(),
            growing: None,
        })
    }
}

impl HasAnchorRule for ReadMessage {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::CheckEntry,
        gate: unmet_obligation,
        at_call: false,
    };
}

let input = AnchorInput {
    code: None,
    primary_span: DUMMY_SP,
    primary_spans: &[],
    spans: Vec::new(),
    message: Some("App"),
    texts: Vec::new(),
    data_call_only: false,
};
let found = GatedAnchors::<Product![ReadMessage]>::resolve_failure(&(), &input);
let (resolved, at_call) = found.expect("the anchor resolves the message");
assert_eq!(resolved.context, "App");
assert!(!at_call);
```

The first anchor that finds a failure decides, so the order of a list matters. An anchor's rule
holds a gate, and the list passes over an anchor whose gate is shut for the diagnostic. This crate
has no anchor of its own. Those of the tool are in crates by what they read, and the context that
wires a list chooses its anchors.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
