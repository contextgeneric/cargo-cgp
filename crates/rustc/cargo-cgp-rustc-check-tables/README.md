[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-check-tables.svg)](https://crates.io/crates/cargo-cgp-rustc-check-tables)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-check-tables/badge.svg)](https://docs.rs/cargo-cgp-rustc-check-tables)

# cargo-cgp-rustc-check-tables

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a mistake in a check table.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A check table asks the compiler to
confirm that a type's wiring provides the traits that it lists. A mistake in the table gives an
error about code that the macro generates, so the tool first has to find out which macro wrote that
code:

```rust
#![feature(rustc_private)]

use cargo_cgp_check_tables::CheckForm;
use cargo_cgp_rustc_check_tables::check_macro_at;
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_impl(new GreetHello)]
    impl Greeter { fn greet(&self) {} }
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHello } }
    check_components! { App { GreeterComponent } }
";

with_tcx(program, |tcx| {
    let macro_of = |name| check_macro_at(tcx.def_span(trait_named(tcx, name)));
    assert_eq!(macro_of("__CheckApp"), Some(CheckForm::CheckComponents));
    assert_eq!(macro_of("CanGreet"), None);
});
```

The answer comes from the place of the code alone, so the tool can ask while the compiler still
resolves names.

The decisions are in the crate `cargo-cgp-check-tables`, which uses no compiler. It asks its context
for each fact, and the providers of this crate answer. They find the check that an entry stands for,
with the provider in a table that checks providers. They also tell it from a check that the program
writes itself, and tell whether its component takes parameters, whether `()` can be those, and
whether its entry is wired, or wired twice.
When an entry leaves the parameters out, `MatchProviderImpls` lists those at which the check would
pass.

`CheckTableReaders` holds the answers to the questions that `cargo-cgp-check-tables` defines. It
leaves out `CanReadCheckMacro`, which a stage asks of its own context. A context that joins
`DefaultNamespace` wires them all with one entry, `@cargo_cgp.check_tables: CheckTableReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
