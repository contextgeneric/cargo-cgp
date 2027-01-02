[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-namespaces.svg)](https://crates.io/crates/cargo-cgp-rustc-namespaces)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-namespaces/badge.svg)](https://docs.rs/cargo-cgp-rustc-namespaces)

# cargo-cgp-rustc-namespaces

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, recognizes a
namespace.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A namespace is a table of wiring
that several contexts can share, and `cgp_namespace!` writes it as a trait of the program. When a
lookup in it fails, the compiler reports an ordinary trait that a type does not implement, while the
mistake is an entry that is missing. This crate tells a namespace from such a trait:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_namespaces::is_namespace_lookup_trait;
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct GreetHello;
    cgp_namespace! { new ShopNamespace { GreeterComponent: GreetHello } }
    pub trait Agent { type Delegate; }
";

with_tcx(program, |tcx| {
    assert!(is_namespace_lookup_trait(tcx, trait_named(tcx, "ShopNamespace")));
    assert!(!is_namespace_lookup_trait(tcx, trait_named(tcx, "Agent")));
});
```

Any program can have a trait whose only item is a type called `Delegate`, as `Agent` above shows. So
a namespace also has to show that CGP is behind it. It does when `cgp_namespace!` wrote it,
whichever crate it is in, or when CGP's own crates define it. A program can also write a namespace
by hand. It is recognized when an entry is for a component or a path, or when it inherits from
another namespace that shows as much, and not when its entries are for ordinary types alone.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
