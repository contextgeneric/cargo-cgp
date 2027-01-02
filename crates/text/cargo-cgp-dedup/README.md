[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-dedup.svg)](https://crates.io/crates/cargo-cgp-dedup)
[![Docs.rs](https://docs.rs/cargo-cgp-dedup/badge.svg)](https://docs.rs/cargo-cgp-dedup)

# cargo-cgp-dedup

**The repeated errors that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
reports once.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and the
compiler checks the wiring only where it is used. One mistake in the wiring therefore gives the same
error at every use. This crate remembers each failure by its cause, wherever it was reported, so
that `cargo-cgp` shows it once:

```rust
use cargo_cgp_dedup::DedupLedger;

let mut ledger = DedupLedger::new();
let mut repeats = |cause: &str| ledger.check_and_record(Some(cause), || unreachable!(), &[]);

assert!(!repeats("`App` lacks the field `name`"));
assert!(!repeats("`App` lacks the field `age`"));
// The first cause again, at another call.
assert!(repeats("`App` lacks the field `name`"));
```

An error whose cause the tool did not find is recognized by its text instead.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
