[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-misdirected-impls.svg)](https://crates.io/crates/cargo-cgp-rustc-misdirected-impls)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-misdirected-impls/badge.svg)](https://docs.rs/cargo-cgp-rustc-misdirected-impls)

# cargo-cgp-rustc-misdirected-impls

**What a provider needs, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, reads it when the provider's impl names the wrong trait.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A component has one trait for
callers and one for providers. A provider that is written for the first is no provider at all, and
the message on that mistake says so. But the impl still states what the provider needs, and if the
context lacks some of it, the program will fail again once the header is right. This crate reads
those needs early:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_misdirected_impls::misdirected_impl_clauses;
use cargo_cgp_rustc_testing::{bound_on, with_subject};

// `#[cgp_impl]` writes an impl like this one when its header names the trait for callers.
let program = "
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self); }
    pub trait HasName {}
    pub struct ShowName;
    impl<__Context__: HasName> CanShow<(u8, __Context__)> for ShowName { fn show(&self) {} }
    pub struct App;
";

with_subject(program, "Subject = (ShowName, App, u8)", |tcx, types, _| {
    let provider = bound_on(tcx, "Shower", types.tuple_fields());
    let needs = misdirected_impl_clauses(tcx, provider).expect("the impl of `ShowName`");
    let traits = needs.iter().filter_map(|clause| clause.as_trait_clause());
    let mut names = traits.map(|bound| tcx.item_name(bound.def_id()));
    assert!(names.any(|name| name.as_str() == "HasName"));
});
```

The provider has to be a type of the program. There is no answer when it also has a proper impl, or
when several such impls could be meant. The impl's own parameters are read from the provider's type,
or from the component's arguments where the header writes a parameter alone, as `T` in `CanShow<T>`.
A need that names any other parameter is left out. An impl does not count when its header plainly
writes other arguments than the component's, as `CanShow<u8>` does for `u16`. The first argument is
the context, which is not compared, so the impl for the pair above answers for `App`.

A second function, `misdirected_impl`, finds the impl itself, so that the tool can tell a failure
that the wrong header alone explains. In both functions, an impl for `GreetWith<u8>` does not count
for `GreetWith<u16>`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
