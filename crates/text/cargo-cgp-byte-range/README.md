[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-byte-range.svg)](https://crates.io/crates/cargo-cgp-byte-range)
[![Docs.rs](https://docs.rs/cargo-cgp-byte-range/badge.svg)](https://docs.rs/cargo-cgp-byte-range)

# cargo-cgp-byte-range

**The range of source bytes behind the span decisions of
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. To find the code that an error is
about, the tool compares the places of two pieces of source. This crate holds such a place as plain
numbers, so the comparisons need no compiler:

```rust
use cargo_cgp_byte_range::ByteRange;

let call = ByteRange { lo: 10, hi: 30 };
let argument = ByteRange { lo: 22, hi: 29 };
let next_call = ByteRange { lo: 30, hi: 40 };

assert!(call.contains(argument));
assert!(!call.overlaps(next_call));
assert!(call.overlaps_or_adjacent(next_call));
```

The comparisons follow those of the compiler's own spans.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
