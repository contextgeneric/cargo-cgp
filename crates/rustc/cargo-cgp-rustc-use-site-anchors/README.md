[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-use-site-anchors.svg)](https://crates.io/crates/cargo-cgp-rustc-use-site-anchors)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-use-site-anchors/badge.svg)](https://docs.rs/cargo-cgp-rustc-use-site-anchors)

# cargo-cgp-rustc-use-site-anchors

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds what failed
from the items that an error's notes point at.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. When a method cannot be called,
the notes of the error point at the struct and at traits. The three parts of this crate take the
context from those places and ask which of its requirements fail. One of them leaves out a
mismatched associated type:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;
extern crate rustc_span;

use cargo_cgp_rustc_anchors::{AnchorInput, HasAnchorRule as _};
use cargo_cgp_rustc_use_site_anchors::{UseSite, UseSiteBlanketTrait, UseSiteConsumer};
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
let method_call = input(codes::E0599, false);
assert!((UseSite::RULE.gate)(&method_call));
assert!((UseSiteConsumer::RULE.gate)(&method_call));
assert!((UseSiteBlanketTrait::RULE.gate)(&method_call));

let mismatch = input(codes::E0271, false);
assert!((UseSite::RULE.gate)(&mismatch));
assert!(!(UseSiteBlanketTrait::RULE.gate)(&mismatch));
```

`UseSite` tries the components that the context wires and that the failing code names: the called
method is one of theirs, or a note points at one of their traits. It leaves out one with parameters
that its entry does not give. `UseSiteConsumer` tries the component traits of the program that the
places name, and `UseSiteBlanketTrait` the other traits with a blanket impl, such as that of a
`#[cgp_fn]`. For a method call, the last one also asks that the method is the trait's own. Both
leave out a trait with parameters, since the places do not say what they are.

Where the error marks a value, these two also take the value's type for the context. The text of the
error decides which type counts for all three, as the note ``required for `App` to implement
`CanGreet` `` does. Almost every other type lacks the trait too, and the error can also mark one of
those, such as a struct that only holds the value.

All three guess, since the places do not say which requirement the code needs. They only take one
that does not hold and that something at the failure names. The first condition alone is not enough,
since a context can wire a component that fails and that nothing uses.

A method can also ask for a trait itself, as `fn visit<Other: CanGreet>(&self, guest: &Other)` does.
Where the error notes that bound, the argument is what fails. The three then read `CanGreet`, and
leave out the trait that has `visit`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
