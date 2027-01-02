[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-context.svg)](https://crates.io/crates/cargo-cgp-rustc-context)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-context/badge.svg)](https://docs.rs/cargo-cgp-rustc-context)

# cargo-cgp-rustc-context

**The context through which [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, asks the compiler about a program.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The tool's decisions are written
without the compiler, as questions to a context. Its readers of the compiler each answer one
question. This crate has the context that joins them: it holds the compiler's handle and a cache,
and names the provider for every question. It also lists the ways to find a failed requirement, and
the kinds of root causes, in the order in which they are tried:

```rust
#![feature(rustc_private)]

use cargo_cgp_facts::{CanFindConsumerTrait as _, CanNameItem as _};
use cargo_cgp_rustc_context::{RustcCache, RustcCx};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
";

with_tcx(program, |tcx| {
    let cache = RustcCache::default();
    let cx = RustcCx { tcx, cache: &cache };
    let greeter = trait_named(tcx, "Greeter");
    let consumer = cx.consumer_trait_of(greeter, None).expect("a component");
    assert_eq!(cx.item_name(consumer), "CanGreet");
});
```

The context borrows the cache, since the compiler lends its handle for one diagnostic at a time
while the cache lasts for the whole compilation. All its wiring is in this crate, since Rust lets a
crate add an entry to a table only when the table or the entry's key is its own.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
