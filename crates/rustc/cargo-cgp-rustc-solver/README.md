[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-solver.svg)](https://crates.io/crates/cargo-cgp-rustc-solver)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-solver/badge.svg)](https://docs.rs/cargo-cgp-rustc-solver)

# cargo-cgp-rustc-solver

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks of the
compiler's trait solver.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The compiler reports the
requirement that failed, and often not the one behind it. This crate asks the solver again, one step
at a time. `holds` says whether a requirement is met, and `impl_where_obligations` lists what the
impl for it requires in turn:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_solver::{holds, impl_where_obligations};
use cargo_cgp_rustc_testing::{bound_on, with_subject};
use rustc_middle::ty::{self, Upcast as _};

let program = "
    pub trait IsPriced {}
    pub trait IsSold {}
    impl<T: IsSold> IsPriced for T {}
";

with_subject(program, "Subject = u8", |tcx, byte, _| {
    let asked = ty::Binder::dummy(bound_on(tcx, "IsPriced", [byte])).upcast(tcx);
    assert!(!holds(tcx, asked));

    // The impl applies, and one of its own requirements is the one that fails.
    let below = impl_where_obligations(tcx, asked).expect("an impl");
    let failing: Vec<_> = below.into_iter().filter(|&bound| !holds(tcx, bound)).collect();
    assert_eq!(failing.len(), 1);
    assert_eq!(tcx.item_name(failing[0].def_id()).as_str(), "IsSold");
});
```

Several impls can match one type, when a bound of one of them fails for it. `matched_impl` then
chooses the one with the most special header, such as one for the type itself before one for a type
parameter. `projected_type` gives the type that an associated type stands for, and
`projection_mismatch` finds one that is another type than the impl requires. `has_instance` tells
whether a type with parameters, such as `Vec<T>`, is a given type for some choice of them.

`holds_under` asks with the bounds that a definition declares. Every other question is asked
without any. `overflows` tells whether the solver leaves a requirement without an answer. It does so
for one that leads to ever larger ones, where it gives up, and for one that a name which does not
resolve could also answer. No answer depends on a lifetime.

A wiring table is such a case: an entry whose key does not resolve answers the lookup of every key.
`delegate_beside_error` then gives the provider of the entry that does resolve, which is the one
that the program has once the name is right. Where no such entry gives a provider, it gives the
compiler's error type. `impl_where_obligations` names that provider in the requirements that it
lists, and each associated type that goes through such a lookup, such as an abstract type of a
context or the output of a handler.

A call can leave a type open. `unknowns_to_placeholders` puts a stand-in in its place, so that a
requirement can be carried from one question to the next. `may_hold_for_some_unknown` asks whether
the solver can rule the requirement out whatever that type is, which it never does for a requirement
on the open type itself.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
