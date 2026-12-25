[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-seeds.svg)](https://crates.io/crates/cargo-cgp-rustc-seeds)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-seeds/badge.svg)](https://docs.rs/cargo-cgp-rustc-seeds)

# cargo-cgp-rustc-seeds

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, turns an entry of a
check back into the requirement that it stands for.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A check names a component by its
key, and groups the parameters of the component's trait into one type. The tool needs the
requirement itself, which the compiler can solve. This crate builds it from the trait and the
grouped parameters:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_seeds::consumer_obligation;
use cargo_cgp_rustc_testing::{trait_named, with_subject};

let program = "
    #[cgp_component(Converter)]
    pub trait CanConvert<From, To> { fn convert(&self, from: From) -> To; }
    pub struct App;
";

with_subject(program, "Subject = (App, (u8, u16))", |tcx, types, _| {
    let [app, params] = types.tuple_fields()[..] else { unreachable!() };
    let required = consumer_obligation(tcx, app, trait_named(tcx, "CanConvert"), params);
    let args = required.expect("the parameters fit the trait").skip_binder().trait_ref.args;
    let types: Vec<String> = args.types().skip(1).map(|ty| ty.to_string()).collect();
    assert_eq!(types, ["u8", "u16"]);
});
```

The trait's own parameters decide how the group is taken apart. A tuple is one parameter for a trait
with one, and several for a trait with as many as it has types. A lifetime comes back out of the
type that holds it in the group. When the group does not fit, there is no requirement, since the
compiler can stop on a malformed one.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
