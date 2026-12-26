[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-name-map.svg)](https://crates.io/crates/cargo-cgp-rustc-name-map)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-name-map/badge.svg)](https://docs.rs/cargo-cgp-rustc-name-map)

# cargo-cgp-rustc-name-map

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the traits
behind each component of a program.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The compiler's messages name a
component by its key, a type that a macro generated and that the program's code rarely mentions. The
programmer knows the component by its two traits: one that callers use, and one that providers
implement. This crate lists both for every key of a program and its dependencies:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_name_map::build_component_name_map;
use cargo_cgp_rustc_testing::with_tcx;

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
";

with_tcx(program, |tcx| {
    let names = build_component_name_map(tcx);
    let greeter = &names["GreeterComponent"];
    assert_eq!(greeter.consumer, "CanGreet");
    assert_eq!(greeter.provider, "Greeter");
});
```

The list goes through every trait that the compiler knows, so the tool builds it only for the first
message that needs it. A second function of the crate takes the compiler's handle from the running
thread for that, and gives an empty list where there is none. A provider trait that no trait for
callers leads to stands for both. A program can also write a trait of its own over a component's
key, and the provider trait that CGP generated then names the key.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
