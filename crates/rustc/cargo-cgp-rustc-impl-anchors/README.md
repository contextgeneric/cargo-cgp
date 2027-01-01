[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-impl-anchors.svg)](https://crates.io/crates/cargo-cgp-rustc-impl-anchors)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-impl-anchors/badge.svg)](https://docs.rs/cargo-cgp-rustc-impl-anchors)

# cargo-cgp-rustc-impl-anchors

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds what failed
from a hand-written impl.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A program can put a trait of its
own above a trait of CGP. When the wiring behind it is broken, the error is on the impl of the
program's trait. The two parts of this crate read that impl. Neither looks at a call that names no
failed requirement:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

use cargo_cgp_rustc_anchors::{AnchorInput, HasAnchorRule as _};
use cargo_cgp_rustc_impl_anchors::{ImplSite, WrapperChain};
use rustc_errors::{ErrCode, codes};
use rustc_span::DUMMY_SP;

let input = |code: ErrCode, data_call_only| AnchorInput {
    code: Some(code),
    primary_span: DUMMY_SP,
    primary_spans: &[],
    spans: Vec::new(),
    message: None,
    texts: Vec::new(),
    data_call_only,
};
for gate in [ImplSite::RULE.gate, WrapperChain::RULE.gate] {
    assert!(gate(&input(codes::E0277, false)));
    assert!(!gate(&input(codes::E0599, true)));
}
```

`ImplSite` reads a failed bound of the impl's own at the caret. For an impl on a context, it also
reads each trait of CGP that the impl's trait requires and that does not hold. `WrapperChain` is for
an impl whose trait requires no such trait itself, such as one on a box that holds the context. It
follows the bounds from impl to impl until it reaches a trait of CGP on a context. An error inside a
method counts only at a call of a method that the impl's trait or a trait above it declares, since
any other error there is about that code.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
