[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-components.svg)](https://crates.io/crates/cargo-cgp-rustc-components)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-components/badge.svg)](https://docs.rs/cargo-cgp-rustc-components)

# cargo-cgp-rustc-components

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the traits and
the key of a component in a program.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A component has a trait that
callers use, a trait that providers implement, and a type that serves as its key in a context's
wiring. An error of the compiler may name any one of them. This crate leads from each to the others,
by the impls that `#[cgp_component]` writes and not by their names:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_components::{consumer_provider_trait, provider_blanket_marker};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub trait Plain {}
";

with_tcx(program, |tcx| {
    let consumer = trait_named(tcx, "CanGreet");
    let provider = trait_named(tcx, "Greeter");
    assert_eq!(consumer_provider_trait(tcx, consumer), Some(provider));

    let key = provider_blanket_marker(tcx, provider).expect("the key of the component");
    assert_eq!(key.to_string(), "GreeterComponent");
    assert_eq!(consumer_provider_trait(tcx, trait_named(tcx, "Plain")), None);
});
```

`marker_provider_trait` goes from the key to the provider trait, and `consumer_of_provider` from
there to the trait that callers use. Both search every trait that the program can reach.
`abstract_type_component_marker` gives the key of a component that `#[cgp_type]` wrote, and
`component_params` the type parameters that a component declares.

The macro `#[cgp_type]` also gives the key a short name. The key stands in a private module, and the
short name in a public module inside it. Beside the trait, the macro exports the key and the public
module. From the key, `key_modules` finds both modules and the short name, and `key_modules_by_name`
does so from either name. `reexport` finds the place of an export beside the trait. `bound_type`
leads from the key to the abstract type that it binds, with that short name.

CGP's own `CanUseComponent` has an impl of the same form as a provider trait, so it reads as one
here, with a parameter for its key. A caller that must tell them apart asks for that trait first.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
