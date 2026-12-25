[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-call-seeds.svg)](https://crates.io/crates/cargo-cgp-rustc-call-seeds)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-call-seeds/badge.svg)](https://docs.rs/cargo-cgp-rustc-call-seeds)

# cargo-cgp-rustc-call-seeds

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reads from a call
which requirement of the wiring it makes.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. When a call fails, the compiler
has no types for its parts that the tool could ask for. This crate reads the type of the value that
a method is called on, and matches the arguments against the method's signature:

```rust
#![feature(rustc_private)]

extern crate rustc_hir;

use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_testing::{trait_named, with_subject};
use rustc_hir::ExprKind;

let program = "
    pub trait CanStore<Item> { fn store(&self, item: Item); }
    pub struct App;
    impl CanStore<u8> for App { fn store(&self, _item: u8) {} }
    pub fn run(app: &App) { app.store(1u8) }
";

with_subject(program, "Subject = App", |tcx, app, _| {
    let call = local_body_exprs(tcx).find_map(|expr| match expr.kind {
        ExprKind::MethodCall(_, receiver, args, _) => Some((receiver, args)),
        _ => None,
    });
    let (receiver, args) = call.expect("the call of `store`");
    let context = receiver_context(tcx, receiver).expect("a context");
    assert_eq!(context, app);
    let can_store = trait_named(tcx, "CanStore");
    let store = tcx.associated_item_def_ids(can_store)[0];
    let required = seed_from_call(tcx, context, can_store, store, args, CallForm::Method);
    let required = required.expect("a requirement").skip_binder().trait_ref;
    assert_eq!(required.args.type_at(1), tcx.types.u8);
});
```

A type that the call leaves open becomes a placeholder, which no message names. When the value's
type cannot be read from the source, there is no context, and the tool looks for the failure in
another way.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
