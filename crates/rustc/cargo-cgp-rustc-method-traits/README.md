[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-method-traits.svg)](https://crates.io/crates/cargo-cgp-rustc-method-traits)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-method-traits/badge.svg)](https://docs.rs/cargo-cgp-rustc-method-traits)

# cargo-cgp-rustc-method-traits

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the trait
behind a method call that fails.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. When a context does not implement
a trait, the compiler can report only that it has no such method. This crate finds the traits of CGP
that declare the method, with those of components first:

```rust
#![feature(rustc_private)]

extern crate rustc_span;

use cargo_cgp_facts::CallTrait;
use cargo_cgp_rustc_method_traits::traits_with_method;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_span::Symbol;

let program = "
    use cgp::prelude::*;
    #[cgp_fn]
    pub fn greet(&self, #[implicit] name: &str) -> String { name.to_owned() }
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub trait Plain { fn greet(&self); }
";

with_tcx(program, |tcx| {
    let found: Vec<_> = traits_with_method(tcx, Symbol::intern("greet"))
        .into_iter()
        .map(|(trait_did, _, kind)| (tcx.item_name(trait_did).to_string(), kind))
        .collect();
    assert_eq!(found, [
        ("CanGreet".to_owned(), CallTrait::Consumer),
        ("Greet".to_owned(), CallTrait::Blanket),
    ]);
});
```

An ordinary trait is left out, and so are the traits of CGP's extensible data and a function without
a receiver. That search goes by the name alone, so it can find more than one trait.

`traits_meant` chooses among them for one call. A trait that is not imported at the call is left
out. Of the others, it prefers those whose method takes as many arguments as the call gives, and
then those whose component the context wires. The caller asks which of them the context fails to
implement.

`trait_items_named` is the search below both, over every trait and any kind of item, and
`is_trait_in_scope` tells whether a trait found this way is imported at the call.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
