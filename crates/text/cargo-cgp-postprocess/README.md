[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-postprocess.svg)](https://crates.io/crates/cargo-cgp-postprocess)
[![Docs.rs](https://docs.rs/cargo-cgp-postprocess/badge.svg)](https://docs.rs/cargo-cgp-postprocess)

# cargo-cgp-postprocess

**The last pass over a message of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, which shows CGP's types as you write them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and its macros
encode names, lists, and paths as types that are hard to read in a compiler error. This crate runs
the steps that make them readable, each on the text that the one before it left. It shortens the
paths, folds the encoded types back to their macros, and names a missing field where the text shows
one:

```rust
use cargo_cgp_postprocess::postprocess_message;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;

let names = AmbiguousNames::default();
let pass = |text, origin| postprocess_message(text, false, origin, &names);

let message = "`app::App: cgp::prelude::HasField<Symbol<1, Chars<'x', Nil>>>` is not satisfied";
let readable = pass(message, Origin::Untransformed);
assert_eq!(readable.as_deref(), Some(r#"`App: HasField<Symbol!("x")>` is not satisfied"#));

// A message of the compiler's own that holds no such type keeps its paths.
assert_eq!(pass("expected `a::Foo`, found `b::Foo`", Origin::Untransformed), None);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
