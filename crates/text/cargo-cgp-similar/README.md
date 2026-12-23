[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-similar.svg)](https://crates.io/crates/cargo-cgp-similar)
[![Docs.rs](https://docs.rs/cargo-cgp-similar/badge.svg)](https://docs.rs/cargo-cgp-similar)

# cargo-cgp-similar

**The names that a program probably meant, for the suggestions of
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a provider
often fails because a field or a wiring key is misspelled. When a similar one exists, `cargo-cgp`
names it in its help. This crate finds that near miss:

```rust
use cargo_cgp_similar::{similar_key, similar_name};

let fields = ["last_name", "first_name"];
assert_eq!(similar_name("frist_name", fields), Some("first_name"));
assert_eq!(similar_name("age", fields), None);

// A wiring key is compared one segment at a time.
let keys = ["@App.GreeterComponent"];
assert_eq!(similar_key("@app.GreeterComponent", keys), Some("@App.GreeterComponent"));

// Two types with similar names are still two types.
assert_eq!(similar_key("@app.u64", ["@app.u32"]), None);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
