[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-walk.svg)](https://crates.io/crates/cargo-cgp-rustc-walk)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-walk/badge.svg)](https://docs.rs/cargo-cgp-rustc-walk)

# cargo-cgp-rustc-walk

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, starts at a failed
requirement and walks to its root causes.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. It follows the failed requirement
through the wiring to what is really missing. `cargo-cgp-walk` holds the rules of that walk and
links no compiler. This crate starts it at a requirement of the compiler, and turns what it finds
into the failure that a message is written from. It also tells what the message is about:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_leaf::{ConsumerFailure, ResolvedClass};
use cargo_cgp_rustc_testing::{bound_on, with_subject};
use cargo_cgp_rustc_walk::class_for;
use rustc_middle::ty::{self, Upcast as _};

let program = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct App;
";

with_subject(program, "Subject = App", |tcx, app, _| {
    let required = ty::Binder::dummy(bound_on(tcx, "CanGreet", [app])).upcast(tcx);
    let class = class_for(tcx, required);
    assert_eq!(class.class, ResolvedClass::Consumer(ConsumerFailure));
    assert!(class.subject_is_context);
});
```

The walk itself starts through `ResolveLeaves` and `ResolveProviderLeaves`, which any context has
that answers the walk's questions. `WalkOverflow` tells instead why the compiler reports an
overflow. A walk finds nothing for a requirement that holds a type parameter, since the wiring of an
unknown type cannot be read. The other names of the crate answer what the walk alone asks of the
compiler, such as whether two requirements are the same one.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
