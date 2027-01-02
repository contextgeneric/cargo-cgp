[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-postprocess.svg)](https://crates.io/crates/cargo-cgp-postprocess)
[![Docs.rs](https://docs.rs/cargo-cgp-postprocess/badge.svg)](https://docs.rs/cargo-cgp-postprocess)

# cargo-cgp-postprocess

**The last pass over a message of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, which shows CGP's types as you write them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and its macros
encode names, lists, and paths as types that are hard to read in a compiler error. This crate runs
the steps that make them readable, each on the text that the one before it left. It shortens the
paths itself, and a context lists the steps that follow. Here they fold the encoded types back to
their macros, then name a missing field where the text shows one:

```rust
use cargo_cgp_missing_field::RewordMissingField;
use cargo_cgp_postprocess::{HasAmbiguousNames, PostprocessText};
use cargo_cgp_resugar_text::{ResugarLists, ResugarPath, ResugarSymbol};
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::{EachPass, Origin, TextPassComponent};
use cgp::prelude::*;

#[derive(HasField)]
struct Message {
    origin: Origin,
    has_field_impls: bool,
    ambiguous: AmbiguousNames,
}

impl HasAmbiguousNames for Message {
    fn ambiguous_names(&self) -> &AmbiguousNames {
        &self.ambiguous
    }
}

delegate_components! {
    Message {
        TextPassComponent: EachPass<Product![
            ResugarSymbol, ResugarPath, ResugarLists, RewordMissingField,
        ]>,
    }
}

// A message of the compiler's own, in a program whose names are all distinct.
let message = Message {
    origin: Origin::Untransformed,
    has_field_impls: false,
    ambiguous: AmbiguousNames::default(),
};

let raw = "`app::App: cgp::prelude::HasField<Symbol<1, Chars<'x', Nil>>>` is not satisfied";
let readable = message.postprocess_text(raw);
assert_eq!(readable.as_deref(), Some(r#"`App: HasField<Symbol!("x")>` is not satisfied"#));

// One that holds no such type keeps its paths.
assert_eq!(message.postprocess_text("expected `a::Foo`, found `b::Foo`"), None);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
