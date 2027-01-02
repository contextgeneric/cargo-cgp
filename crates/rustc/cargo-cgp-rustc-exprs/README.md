[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-exprs.svg)](https://crates.io/crates/cargo-cgp-rustc-exprs)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-exprs/badge.svg)](https://docs.rs/cargo-cgp-rustc-exprs)

# cargo-cgp-rustc-exprs

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reads the type of an
expression while the compiler reports an error.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The arguments of a call tell what
the call was meant to do. The compiler's type checker knows their types, but it can report errors of
its own, and it must not run while another error is reported. This crate reads a type from what the
program writes instead:

```rust
#![feature(rustc_private)]

extern crate rustc_infer;
extern crate rustc_middle;

use cargo_cgp_rustc_exprs::ExprTyper;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_middle::ty::TypingMode;
use rustc_middle::ty::print::with_forced_trimmed_paths;

with_tcx(r#"pub fn port() -> Option<u16> { "80".parse::<u16>().ok() }"#, |tcx| {
    let function = tcx.hir_body_owners().next().expect("a function");
    let body = tcx.hir_body_owned_by(function).value;

    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ty = ExprTyper::new(&infcx).ty(body).expect("a type");
    assert_eq!(with_forced_trimmed_paths!(ty.to_string()), "Option<u16>");
});
```

The typer reads variables, literals, tuples, references, and calls, among others. It gives no type
for an expression that it cannot read, such as a number without a suffix, and leaves a part of a
type open where the program does not write it. `unify_call_inputs` compares the arguments of a call
with the signature that it calls, and `call_fixed_arguments` tells what the call then says of the
trait's parameters, apart from a type that has a lifetime. `lower_hir_ty` reads a type that the
program writes: a named type with its arguments, a tuple, a reference, or a slice. It declines any
other, such as an array, a function pointer, or a type parameter.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
