[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-signals.svg)](https://crates.io/crates/cargo-cgp-signals)
[![Docs.rs](https://docs.rs/cargo-cgp-signals/badge.svg)](https://docs.rs/cargo-cgp-signals)

# cargo-cgp-signals

**The phrasings of the Rust compiler that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's
error toolchain, recognizes.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. The tool first looks at an error's
text, to find out whether CGP may be involved at all. This crate holds the phrasings that several
parts of the tool look for, and reads the name that a message is about:

```rust
use cargo_cgp_signals::{mentions_wiring_text, unresolved_type_name};

let message = "the trait bound `App: CanUseComponent<GreeterComponent>` is not satisfied";
assert!(mentions_wiring_text(message));
assert!(!mentions_wiring_text("mismatched types"));

let message = "cannot find type `GreeterComponent` in this scope";
assert_eq!(unresolved_type_name(message), Some("GreeterComponent"));
```

A match only makes an error a candidate. The tool still asks the compiler for the real cause before
it rewrites anything.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
