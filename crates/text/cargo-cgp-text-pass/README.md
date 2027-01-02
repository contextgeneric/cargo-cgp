[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-text-pass.svg)](https://crates.io/crates/cargo-cgp-text-pass)
[![Docs.rs](https://docs.rs/cargo-cgp-text-pass/badge.svg)](https://docs.rs/cargo-cgp-text-pass)

# cargo-cgp-text-pass

**Running the steps that make a compiler error readable, one after another, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, does.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and its macros
encode names, lists, and paths as types that are hard to read in a compiler error. `cargo-cgp`
writes each kind of type back as you write it, in a step of its own. This crate gives those steps
one trait, `CanRecoverText`, and the provider `EachPass`, which runs a list of them. Each step reads
the text that the one before it left:

```rust
use cargo_cgp_text_pass::{CanRecoverText, EachPass, TextPass, TextPassComponent};
use cgp::prelude::*;

/// Writes the empty type-level string as its macro call.
#[cgp_impl(new EmptySymbol)]
impl TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        let raw = "Symbol<0, Nil>";
        text.contains(raw).then(|| text.replace(raw, r#"Symbol!("")"#))
    }
}

/// Writes a list of one symbol as its macro call, once the symbol is written as one.
#[cgp_impl(new ListOfOneSymbol)]
impl TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        let symbol = text.strip_prefix("Cons<Symbol!(")?.strip_suffix("), Nil>")?;
        Some(format!("Product![Symbol!({symbol})]"))
    }
}

struct App;

delegate_components! {
    App {
        TextPassComponent: EachPass<Product![EmptySymbol, ListOfOneSymbol]>,
    }
}

let raw = "Cons<Symbol<0, Nil>, Nil>";
assert_eq!(App.recover_text(raw).as_deref(), Some(r#"Product![Symbol!("")]"#));
assert_eq!(App.recover_text("a plain message"), None);
```

The crate also has `Origin`, which says whether `cargo-cgp` or the compiler wrote a message. A step
can read it from its context, to write a path differently in each case.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
