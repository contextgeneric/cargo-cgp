[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-syntax.svg)](https://crates.io/crates/cargo-cgp-syntax)
[![Docs.rs](https://docs.rs/cargo-cgp-syntax/badge.svg)](https://docs.rs/cargo-cgp-syntax)

# cargo-cgp-syntax

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reads the Rust text
that a compiler message holds.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. By the time a message reaches the
tool, its types are plain text, such as `HasField<Symbol!("name")>`. This crate tells the code in
such a text from its string literals, so a `::` inside a string is never taken for a path:

```rust
use cargo_cgp_syntax::{code_chars, is_ident, is_primitive_type, string_literal_end};

let text = r#"Symbol!("a::b")"#;
let code: String = code_chars(text).map(|(_, c)| c).collect();
assert_eq!(code, "Symbol!()");
assert_eq!(string_literal_end(text, 8), 14);

// `Path!` reads a lowercase name as a symbol, unless it is a primitive type.
assert!(is_ident("app") && !is_primitive_type("app"));
assert!(is_primitive_type("u32"));
```

It also holds the rules by which CGP's `Path!` macro reads a name. The tool's diagnostics and its
`cargo cgp expand` command both follow them, so the two spell a name alike.

To find a generic type in a message, the tool looks for the type's name and the `<` right after it.
A name can also end a longer one, as `Cons` ends `PathCons`, so the search takes a name only where it
stands alone:

```rust
use cargo_cgp_syntax::{after_opening, find_opening};

let text = "PathCons<Name, Nil> or Cons<u8, Nil>";
assert_eq!(find_opening(text, "Cons"), Some(23));
assert_eq!(after_opening(&text[23..], "Cons"), Some("u8, Nil>"));
```

It reads the text as it stands, so a name inside a string literal is found as well.

The arguments of a type are split at its own commas, and those inside an argument stay:

```rust
use cargo_cgp_syntax::{last_segment, split_generics, split_top_level};

let (path, args) = split_generics("cgp::IsProviderFor<GreeterComponent, App, (u8, u16)>").unwrap();
assert_eq!(last_segment(path), "IsProviderFor");
assert_eq!(split_top_level(args), ["GreeterComponent", " App", " (u8, u16)"]);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
