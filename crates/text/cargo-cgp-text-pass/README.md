[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-text-pass.svg)](https://crates.io/crates/cargo-cgp-text-pass)
[![Docs.rs](https://docs.rs/cargo-cgp-text-pass/badge.svg)](https://docs.rs/cargo-cgp-text-pass)

# cargo-cgp-text-pass

**Telling a message that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
wrote from one that the compiler wrote.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. It leaves other errors alone,
apart from the CGP types that it can write in a readable form. This crate names the two cases, which
decide how much of a message's text changes:

```rust
use cargo_cgp_text_pass::Origin;

/// Whether a path is written as the macro call that names the same type.
fn wraps_paths(origin: Origin) -> bool {
    match origin {
        // The tool's own sentences name a path bare, as in `@app.GreeterComponent`.
        Origin::Rewritten => false,
        // A reader meets the path as a type, as in `Path!(@app.GreeterComponent)`.
        Origin::Untransformed => true,
    }
}

assert!(wraps_paths(Origin::Untransformed));
assert!(!wraps_paths(Origin::Rewritten));
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
