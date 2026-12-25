[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-buffer.svg)](https://crates.io/crates/cargo-cgp-buffer)
[![Docs.rs](https://docs.rs/cargo-cgp-buffer/badge.svg)](https://docs.rs/cargo-cgp-buffer)

# cargo-cgp-buffer

**The diagnostics that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
holds until a compilation ends.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. One mistake can give several
errors, and only all of them together show which ones say the same. The tool therefore keeps each
diagnostic in a buffer. This crate has the entries of that buffer. An entry that may restate another
waits as a pending one, until the buffer is settled:

```rust
#![feature(rustc_private)]

extern crate rustc_errors;

use cargo_cgp_buffer::{BufEntry, PendingEntry, PendingKind, settle_pending};
use rustc_errors::{DiagInner, Level};

let header = "[CGP-E001] the consumer trait `CanGreet` is not implemented for context `App`";
let buffer = || {
    let kind = PendingKind::Declined { headers: vec![header.to_owned()] };
    let diag = DiagInner::new(Level::Error, header);
    vec![BufEntry::Pending(Box::new(PendingEntry { diag, kind }))]
};

// Another report gave the root cause under the same headline.
assert!(settle_pending(buffer(), &[], |recorded| recorded == header).is_empty());
// No other report did, so this one is shown.
assert_eq!(settle_pending(buffer(), &[], |_| false).len(), 1);
```

Settling at the end makes the result the same whichever of two errors came first. An entry of a
traced failure also keeps the diagnostic as the compiler built it, for the case that the tool cannot
write its own.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
