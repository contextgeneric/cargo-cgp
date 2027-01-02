[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-method-calls.svg)](https://crates.io/crates/cargo-cgp-rustc-method-calls)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-method-calls/badge.svg)](https://docs.rs/cargo-cgp-rustc-method-calls)

# cargo-cgp-rustc-method-calls

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds the method
call that an error is about.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. Many of these errors appear where
a method is called. The caret of such an error is on the method's name, on an argument, or on the
whole call. This crate finds the call:

```rust
#![feature(rustc_private)]

extern crate rustc_hir;

use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_method_calls::method_calls_at;
use cargo_cgp_rustc_testing::with_tcx;
use rustc_hir::ExprKind;

with_tcx("pub fn trimmed(text: &str) -> &str { text.trim() }", |tcx| {
    // The place of the whole call, where an error on what it returns has its caret.
    let caret = local_body_exprs(tcx).find_map(|expr| match expr.kind {
        ExprKind::MethodCall(..) => Some(expr.span),
        _ => None,
    });
    let calls = method_calls_at(tcx, &[caret.expect("the call of `trim`")]);
    let methods: Vec<_> = calls.iter().map(|call| call.method.to_string()).collect();
    assert_eq!(methods, ["trim"]);
});
```

A caret inside an argument, or inside the value that the method is called on, is about that part's
own code. It therefore does not count for the call around it.

rustc can take the function of a provider trait for the method that a call means, and suggest to
call it without the value. `CanFindLeftOutContext` tells whether the call then lacks the context,
which such a function takes as an argument. A call on a provider's own value gives it.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
