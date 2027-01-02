[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-builder-steps.svg)](https://crates.io/crates/cargo-cgp-rustc-builder-steps)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-builder-steps/badge.svg)](https://docs.rs/cargo-cgp-rustc-builder-steps)

# cargo-cgp-rustc-builder-steps

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the builder
steps of a program.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. With `#[builder]`, a function
becomes a step that sets one field of a context while the context is built. When a build lacks a
field, the message can name the step that would set it. This crate finds such a step by the marker
trait that the macro gives it:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_builder_steps::builder_steps_setting;
use cargo_cgp_rustc_testing::with_subject;

let program = "
    #[derive(CgpData)]
    pub struct App { pub width: u8 }
    #[cgp_fn]
    #[builder(width => build_width)]
    pub fn default_width(&self) -> u8 { 1 }
";

with_subject(program, "Subject = App", |tcx, app, _| {
    assert_eq!(builder_steps_setting(tcx, app, "width"), ["build_width"]);
});
```

Only the steps of the crate under check are listed, and only those that go on with a build. One that
starts a build or that chains others is left out, and so is a step whose type is not the field's. A
step can also have a type or constant parameter in its type, which each call chooses. It is listed
when some choice gives the field's type, so a step for a `Vec<T>` sets a `Vec<u8>` and no `String`.
Lifetimes are left out of the comparison.

`builder_step_marker` tells what any one step builds, and `builder_step_method` names its method. A
trait that a program writes by hand is no step, even if it builds a field.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
