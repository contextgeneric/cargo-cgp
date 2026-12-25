[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-explain-footer.svg)](https://crates.io/crates/cargo-cgp-explain-footer)
[![Docs.rs](https://docs.rs/cargo-cgp-explain-footer/badge.svg)](https://docs.rs/cargo-cgp-explain-footer)

# cargo-cgp-explain-footer

**The `rustc --explain` footer below the errors of
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. The compiler ends its output with
the codes of its errors that `rustc --explain` knows. Since the tool merges errors and drops their
repeats, it writes that footer again for the errors that are left. This crate reads the footer's
lines and decides what each becomes:

```rust
use cargo_cgp_explain_footer::rebuild_footer;

let printed = [
    "Some errors have detailed explanations: E0277, E0599.",
    "For more information about an error, try `rustc --explain E0277`.",
];
// Only errors with the code E0599 are left, so the compiler's own line for a single code fits.
let rebuilt = rebuild_footer(&printed, |code| code == "E0599").unwrap();
let pointer = "For more information about this error, try `rustc --explain E0599`.";
assert_eq!(rebuilt, [None, Some(pointer.to_owned())]);
```

When a new version of the compiler words the footer in a way that the crate cannot read, the tool
prints the footer unchanged.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
