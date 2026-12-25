[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-flush.svg)](https://crates.io/crates/cargo-cgp-flush)
[![Docs.rs](https://docs.rs/cargo-cgp-flush/badge.svg)](https://docs.rs/cargo-cgp-flush)

# cargo-cgp-flush

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, renders the
diagnostics that it held until a compilation ended.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. One mistake can make several
checks fail, and the compiler then prints an error for each. Once every diagnostic is in the buffer,
this crate merges the failures that share a root cause into one block, which names every place. It
also draws each part of a dependency chain once, merges an error that the compiler repeats on one
line, and corrects the closing line that lists the codes:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;

use cargo_cgp_flush::rebuild_explain_footers;
use cargo_cgp_rustc_diag::main_message_text;
use rustc_errors::codes::E0277;
use rustc_errors::{DiagInner, Level};

let mut error = DiagInner::new(Level::Error, "[CGP-E001] the consumer trait is not implemented");
error.code = Some(E0277);
// The compiler wrote this line for all its errors. That of `E0599` restated the one above.
let list = "Some errors have detailed explanations: E0277, E0599.";
let pointer = "For more information about an error, try `rustc --explain E0277`.";
let footer = |text| DiagInner::new(Level::FailureNote, text);
let mut shown = vec![error, footer(list), footer(pointer)];

rebuild_explain_footers(&mut shown);

let texts: Vec<_> = shown.iter().filter_map(main_message_text).collect();
assert_eq!(texts[1..], ["For more information about this error, try `rustc --explain E0277`."]);
```

The blocks are written over a context, which says how a cause is worded and merged and how a message
is post-processed. A test can therefore render a buffer without the rest of the tool.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
