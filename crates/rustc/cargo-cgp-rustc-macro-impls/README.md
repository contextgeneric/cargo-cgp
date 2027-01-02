[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-macro-impls.svg)](https://crates.io/crates/cargo-cgp-rustc-macro-impls)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-macro-impls/badge.svg)](https://docs.rs/cargo-cgp-rustc-macro-impls)

# cargo-cgp-rustc-macro-impls

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, knows that a macro
of CGP wrote an impl.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The impl behind an error is often
one that a macro wrote, and advice such as "add it to `#[uses]`" fits only a definition that takes
the attribute. This crate reads which macro an impl comes from, off the places in the source that
the compiler keeps for it:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_macro_impls::is_cgp_definition_impl;
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_fn]
    pub fn wave(&self) {}
    pub trait Plain {}
    impl<Context> Plain for Context {}
";

with_tcx(program, |tcx| {
    let impl_of = |name| tcx.all_impls(trait_named(tcx, name)).next().expect("an impl");
    assert!(is_cgp_definition_impl(tcx, impl_of("Wave")));
    assert!(!is_cgp_definition_impl(tcx, impl_of("Plain")));
});
```

The definitions are those of `#[cgp_fn]`, `#[cgp_impl]`, and `#[cgp_module]`. `is_cgp_builder_impl`
recognizes the impl of a `#[cgp_builder]`, and `is_cgp_auto_dispatch_impl` those that a
`#[cgp_auto_dispatch]` writes. Each asks `is_from_macro_of_cgp`, which compares the macro's own
definition. So they also hold under a renaming import, and a macro of the program that
has the same name does not count. They need the names of the program to be resolved.

`context_param_span` finds the type parameter that the macros add to an impl for the context, by its
reserved name, `__Context__`. It stands where the macro was called.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
