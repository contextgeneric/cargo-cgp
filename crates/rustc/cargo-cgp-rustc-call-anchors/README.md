[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-call-anchors.svg)](https://crates.io/crates/cargo-cgp-rustc-call-anchors)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-call-anchors/badge.svg)](https://docs.rs/cargo-cgp-rustc-call-anchors)

# cargo-cgp-rustc-call-anchors

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds what failed
from the call that an error points at.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A failing call says which
requirement it needs, through its method, the value it is called on, and its arguments. The five
parts of this crate read these from the source, each for another kind of call. When the compiler
found no method of the name, only two of them look at the call:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

use cargo_cgp_rustc_anchors::{AnchorInput, HasAnchorRule as _};
use cargo_cgp_rustc_call_anchors::{BoundCall, CallSite, DataCall, DispatchCall, ProviderCall};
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
let not_found = input(codes::E0599, true);
assert!((DispatchCall::RULE.gate)(&not_found));
assert!((DataCall::RULE.gate)(&not_found));
assert!(!(CallSite::RULE.gate)(&not_found));
assert!(!(ProviderCall::RULE.gate)(&not_found));
assert!(!(BoundCall::RULE.gate)(&not_found));
```

`CallSite` reads a method of a component's trait or of a `#[cgp_fn]`, and `DataCall` an operation on
extensible data. `DispatchCall` reads a method that the compiler did not find, of a
`#[cgp_auto_dispatch]` trait or of another trait that is imported at the call. `ProviderCall` reads
a function that is called on a provider itself, and `BoundCall` the bounds of a generic function or
of a tuple struct, but not an error on the value that such a call gives. A method name can fit
several traits, so each part asks whether the requirement that it found holds, and leaves the call
alone when it does.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
