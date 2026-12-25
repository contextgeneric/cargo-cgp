[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rejected-derives.svg)](https://crates.io/crates/cargo-cgp-rejected-derives)
[![Docs.rs](https://docs.rs/cargo-cgp-rejected-derives/badge.svg)](https://docs.rs/cargo-cgp-rejected-derives)

# cargo-cgp-rejected-derives

**The error of a CGP data derive that rejects an enum, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, recognizes it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and
`#[derive(CgpData)]` lets generic code take an enum apart by its variants. The derive accepts a
variant that holds one unnamed field or none, and rejects any other with an error of its own. The
enum then lacks the derived traits, so each use of them fails as well. `cargo-cgp` shows the
derive's error and drops a failure that only restates it. This crate recognizes the derive's error
by its message:

```rust
use cargo_cgp_rejected_derives::is_rejected_variant_text;

assert!(is_rejected_variant_text(
    "the variant `Rect` holds named fields, but a variant holds one unnamed field or none; move the \
     fields into a payload struct, as `Rect(Rect)`"
));
assert!(!is_rejected_variant_text("cannot find type `Rect` in this scope"));
```

The crate also decides which enums the derive rejected. `RecordRejectedVariant` keeps the place of
each such error and leaves the error as it is. When a use of the enum fails later, `RejectedEnums`
gives the names of the enums that have a variant at one of those places. `cargo-cgp` then drops the
failure when each of its causes is a trait that such an enum lacks. A test can list the enums of a
program itself, since no answer names a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
