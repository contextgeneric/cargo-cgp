[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-resugar-text.svg)](https://crates.io/crates/cargo-cgp-resugar-text)
[![Docs.rs](https://docs.rs/cargo-cgp-resugar-text/badge.svg)](https://docs.rs/cargo-cgp-resugar-text)

# cargo-cgp-resugar-text

**Folding CGP's type-level encodings in a compiler error back to the macros that you write, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, does.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and its macros
encode names, lists, and paths as types. A program writes `Symbol!("x")`, and the compiler prints
`Symbol<1, Chars<'x', Nil>>`. This crate finds such types in a message, and folds back those whose
structure it can read exactly:

```rust
use cargo_cgp_resugar_text::{resugar_lists, resugar_path, resugar_symbol};

// A field's name is folded first, since the list's own spelling needs it.
let named = resugar_symbol("Cons<Field<Symbol<1, Chars<'x', Nil>>, u64>, Nil>").unwrap();
assert_eq!(named, r#"Cons<Field<Symbol!("x"), u64>, Nil>"#);
assert_eq!(resugar_lists(&named).as_deref(), Some("Struct! { x: u64 }"));

// A path is written bare, or as the macro call that names the same type.
let path = "PathCons<GreeterComponent, PathCons<String, Nil>>";
assert_eq!(resugar_path(path, false).as_deref(), Some("@GreeterComponent.String"));
assert_eq!(resugar_path(path, true).as_deref(), Some("Path!(@GreeterComponent.String)"));

// A type that no macro spells stays as the compiler printed it.
assert_eq!(resugar_lists("Cons<u64, RestOfList>"), None);
```

The crate reads only the text, so it goes by the names of the types and by their structure. Each of
these three functions also has a provider, such as `ResugarSymbol`, which a CGP context can run as
one step of a [`cargo-cgp-text-pass`](https://crates.io/crates/cargo-cgp-text-pass) list.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
