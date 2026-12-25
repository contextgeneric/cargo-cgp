[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-emitter.svg)](https://crates.io/crates/cargo-cgp-emitter)
[![Docs.rs](https://docs.rs/cargo-cgp-emitter/badge.svg)](https://docs.rs/cargo-cgp-emitter)

# cargo-cgp-emitter

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, takes the compiler's
diagnostics and passes on its own.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. This crate stands in for the part
of the compiler that prints a diagnostic. It holds back what the compiler reports while it checks
types, since the tool may not ask the compiler anything at that moment. It transforms those
diagnostics once that phase has ended, and any other as it arrives. All of them are written when the
compilation ends. A bug in the tool must not cost an error, so a step that panics gives the
diagnostic back as the compiler built it:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;

use cargo_cgp_emitter::transform_or_original;
use cargo_cgp_rustc_diag::main_message_text;
use rustc_errors::{DiagInner, Level};

let diag = DiagInner::new(Level::Error, "mismatched types");
let kept = transform_or_original(diag, "https://example.com/issues", |_diag, _original| {
    panic!("a bug in the tool");
});

let kept = kept.expect("the step panicked");
assert_eq!(main_message_text(&kept), Some("mismatched types"));
// A note says what happened, and where to report it.
assert_eq!(kept.children.len(), 1);
```

The crate names neither the mistakes that the tool explains nor the output format. A context chooses
them: the steps that recognize a mistake, the search for a failure's root cause, and the compiler's
own emitter that prints the result. Any context that chooses all of them gets the transform and the
final writing.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
