[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-impls.svg)](https://crates.io/crates/cargo-cgp-rustc-impls)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-impls/badge.svg)](https://docs.rs/cargo-cgp-rustc-impls)

# cargo-cgp-rustc-impls

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds an impl in the
program that it checks.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP's macros write impls, and many
errors are about one of them. This crate finds the impls that the crate under check writes, and
answers what one is for. `owner_has_impl_of` asks whether a type has an impl of its own, as a wired
context does. An impl for every type of some kind is not its own:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_impls::owner_has_impl_of;
use cargo_cgp_rustc_testing::{trait_named, with_subject};

let program = "
    pub trait IsPriced {}
    pub struct Store<T>(pub T);
    impl IsPriced for Store<u8> {}
    pub trait IsSold {}
    impl<T> IsSold for T {}
";

with_subject(program, "Subject = Store<u16>", |tcx, store, _| {
    // An impl counts whatever the arguments of the type are.
    assert!(owner_has_impl_of(tcx, trait_named(tcx, "IsPriced"), store));
    assert!(!owner_has_impl_of(tcx, trait_named(tcx, "IsSold"), store));
});
```

`local_trait_impls` lists the trait impls of the crate. `impls_declaring_param_at` keeps those with
a generic parameter at a place in the source, and `enclosing_trait_impl` finds the impl around a
definition, such as a method's body. For a decision that knows no compiler, the crate has providers
of four questions: whether a type has an impl of its own, which impls stand at a place, what an impl
implements, and which types it bounds by a trait.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
