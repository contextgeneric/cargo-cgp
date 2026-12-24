[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-coded-header.svg)](https://crates.io/crates/cargo-cgp-coded-header)
[![Docs.rs](https://docs.rs/cargo-cgp-coded-header/badge.svg)](https://docs.rs/cargo-cgp-coded-header)

# cargo-cgp-coded-header

**The coded headlines of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. A headline that it writes starts
with a code in brackets, which names the class of the mistake. This crate takes such a headline
apart, and tells it from one that the tool did not write. It also tells the code of a class from the
codes that the tool gives to the steps of a dependency chain and to its root cause:

```rust
use cargo_cgp_coded_header::{carries_class_code, split_code};

let headline = "[CGP-E001] the consumer trait `CanGreet` is not implemented for context `App`";
let (code, sentence) = split_code(headline).unwrap();
assert_eq!(code, "CGP-E001");
assert!(sentence.starts_with("the consumer trait `CanGreet`"));

assert_eq!(split_code("the trait bound `f64: Eq` is not satisfied"), None);

assert!(carries_class_code(headline));
assert!(!carries_class_code("[CGP-E110] missing field `name` on `App`"));
```

The [error codes page](https://contextgeneric.dev/docs/tooling/cargo-cgp/error-codes) says what each
code means.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
