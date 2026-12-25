[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-emitter-context.svg)](https://crates.io/crates/cargo-cgp-emitter-context)
[![Docs.rs](https://docs.rs/cargo-cgp-emitter-context/badge.svg)](https://docs.rs/cargo-cgp-emitter-context)

# cargo-cgp-emitter-context

**The contexts of the emitter of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, one for each output format.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The parts of the emitter are
written over a context that chooses among them, and the choices are in this crate. It lists the
steps that each recognize one kind of mistake, in the order in which they are tried. It also names
what answers the emitter's questions about a program, and lists the passes that make a message
readable:

```rust
#![feature(rustc_private)]

use cargo_cgp_emitter_context::MessageCx;
use cargo_cgp_postprocess::PostprocessText as _;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;

let cx = MessageCx {
    origin: Origin::Untransformed,
    has_field_impls: false,
    ambiguous: &AmbiguousNames::default(),
};
let message = "PathCons<Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>, Nil>";
assert_eq!(cx.postprocess_text(message).as_deref(), Some("Path!(@app)"));
```

The compiler prints diagnostics either as JSON, which cargo asks for, or as text. Each format has a
context with the compiler's own emitter for it, and both share every other choice. One function of
the crate puts the right context into a session of the compiler, and another runs the passes over
the errors that the compiler gave while it looked up names.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. This crate is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
