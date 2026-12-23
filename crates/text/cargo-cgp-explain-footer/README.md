[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-explain-footer.svg)](https://crates.io/crates/cargo-cgp-explain-footer)
[![Docs.rs](https://docs.rs/cargo-cgp-explain-footer/badge.svg)](https://docs.rs/cargo-cgp-explain-footer)

# cargo-cgp-explain-footer

**The `rustc --explain` footer below the errors of
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. The compiler ends its output with
the codes of its errors that `rustc --explain` knows. Since the tool merges errors and drops their
repeats, it writes that footer again for the errors that are left. This crate reads and writes its
lines:

```rust
use cargo_cgp_explain_footer::{explain_footer_codes, explain_list_text, explain_pointer_text};

let printed = "Some errors have detailed explanations: E0277, E0599.";
let mut codes = explain_footer_codes(printed);
assert_eq!(codes, ["E0277", "E0599"]);
assert_eq!(explain_list_text(&codes), printed);

// With one code left, the compiler's own line for a single code fits.
codes.pop();
assert_eq!(
    explain_pointer_text(&codes[0], true),
    "For more information about this error, try `rustc --explain E0277`."
);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
