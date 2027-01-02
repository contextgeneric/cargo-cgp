[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-labels.svg)](https://crates.io/crates/cargo-cgp-rustc-labels)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-labels/badge.svg)](https://docs.rs/cargo-cgp-rustc-labels)

# cargo-cgp-rustc-labels

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, names a step on the
way to a root cause.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A message shows the chain of
requirements from the failed check to its cause. The compiler states each one as a trait that a type
should implement. This crate names it by the part that it plays in CGP:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_labels::label_for;
use cargo_cgp_rustc_testing::{bound_on, with_subject};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Upcast as _};

let program = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct GreetHello;
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHello } }
";

with_subject(program, "Subject = App", |tcx, app, _| {
    let required = ty::Binder::dummy(bound_on(tcx, "CanGreet", [app])).upcast(tcx);
    let step = with_forced_trimmed_paths!(label_for(tcx, required, app)).expect("a step");
    assert_eq!(
        step.render(),
        "[CGP-E101] consumer trait impl `CanGreet` for context `App`",
    );
});
```

A requirement that tells the reader nothing has no name, such as the lookup of a key in a table, so
the chain leaves it out. A lookup that is redirected to a path is a step of its own. A builder or an
extractor is named in words, since its type is one that a derive generates.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
