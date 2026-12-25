[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-caret.svg)](https://crates.io/crates/cargo-cgp-caret)
[![Docs.rs](https://docs.rs/cargo-cgp-caret/badge.svg)](https://docs.rs/cargo-cgp-caret)

# cargo-cgp-caret

**Where an error's caret sits, for [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. Before it explains a call, the
tool checks that the error is about that call, and not about another mistake inside one of its
arguments. This crate decides that from the places of the caret and of the code:

```rust
use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_caret::{CaretPlace, Operand, caret_place, is_about_call};

// The call `person.greet(count(x))`, with its receiver and its argument.
let call = ByteRange { lo: 0, hi: 22 };
let operands = [ByteRange { lo: 0, hi: 6 }, ByteRange { lo: 13, hi: 21 }]
    .map(|range| Operand { range, is_caret: false });

let method_name = ByteRange { lo: 7, hi: 12 };
assert!(is_about_call(method_name, call, operands));

let inside_the_argument = ByteRange { lo: 19, hi: 20 };
assert!(!is_about_call(inside_the_argument, call, operands));

// An impl whose one method body spans bytes 30 to 40.
let place = caret_place(method_name, ByteRange { lo: 0, hi: 50 }, &[ByteRange { lo: 30, hi: 40 }]);
assert_eq!(place, CaretPlace::ImplHeader);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
