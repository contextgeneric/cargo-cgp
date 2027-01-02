[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-missing-field.svg)](https://crates.io/crates/cargo-cgp-missing-field)
[![Docs.rs](https://docs.rs/cargo-cgp-missing-field/badge.svg)](https://docs.rs/cargo-cgp-missing-field)

# cargo-cgp-missing-field

**Naming the missing field behind a compiler error, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, does.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and its getters
read a context's fields through the trait `HasField`. When a context lacks a field, the compiler
reports a `HasField` bound that is not satisfied. This crate rewrites that report to name the field,
where the text shows that the context implements `HasField` for another one:

```rust
use cargo_cgp_missing_field::{context_has_hasfield_impls, rewrite_missing_fields};

let message = r#"the trait `HasField<Symbol!("height")>` is not implemented for `Rectangle`
but trait `HasField<Symbol!("width")>` is implemented for it"#;

let derives = context_has_hasfield_impls(message);
let rewritten = rewrite_missing_fields(message, derives);
assert_eq!(rewritten.as_deref(), Some("missing field `height` on `Rectangle`"));
```

Where the text shows no other field, the context may lack the derive instead, so the message keeps
the compiler's words. The provider `RewordMissingField` runs the rewrite as one step of a
[`cargo-cgp-text-pass`](https://crates.io/crates/cargo-cgp-text-pass) list.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
