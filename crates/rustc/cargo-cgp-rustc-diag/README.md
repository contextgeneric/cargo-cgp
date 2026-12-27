[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-diag.svg)](https://crates.io/crates/cargo-cgp-rustc-diag)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-diag/badge.svg)](https://docs.rs/cargo-cgp-rustc-diag)

# cargo-cgp-rustc-diag

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reads and edits a
diagnostic of the compiler.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The crates that decide what a
message should say work on text and link no compiler. This crate stands between them and the
compiler's own type of a diagnostic, `DiagInner`. It writes a planned message into an error like
this:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;

use cargo_cgp_plan::{ClassPlan, SpanPolicy};
use cargo_cgp_rustc_diag::{apply_reshape, main_message_text};
use rustc_errors::{DiagInner, Level};

let mut diag = DiagInner::new(Level::Error, "conflicting implementations of trait");
let plan = ClassPlan {
    header: "the key `GreeterComponent` is wired twice".to_owned(),
    notes: Vec::new(),
    helps: Vec::new(),
};
let helps = vec!["remove one of the entries".to_owned()];
apply_reshape(&mut diag, plan, helps, SpanPolicy::Keep);

assert_eq!(main_message_text(&diag), Some("the key `GreeterComponent` is wired twice"));
assert_eq!(diag.children.len(), 1);
```

The other functions read a diagnostic's text, code, and places, merge the places of several
diagnostics, and keep or drop its suggestions. One of them runs the text passes of a context over
every message and label. The functions that read or rewrite text leave out a message that the
compiler still has to translate.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
