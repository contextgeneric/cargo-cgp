[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-wired-types.svg)](https://crates.io/crates/cargo-cgp-rustc-wired-types)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-wired-types/badge.svg)](https://docs.rs/cargo-cgp-rustc-wired-types)

# cargo-cgp-rustc-wired-types

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, tells which type of
a program is a context.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The wiring belongs to a type, the
context, and most messages have to name it. Nothing in the compiler marks a type as a context. This
crate goes by the wiring itself, which CGP writes as impls on the type:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_testing::with_subject;
use cargo_cgp_rustc_wired_types::{carries_wiring, is_context_adt};

let program = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_impl(new GreetHello)]
    impl Greeter { fn greet(&self) {} }
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHello } }
";

with_subject(program, "Subject = (App, Vec<App>)", |tcx, pair, _| {
    let [app, list] = pair.tuple_fields()[..] else {
        panic!("the subject is a pair");
    };
    assert!(carries_wiring(tcx, app));
    assert!(!is_context_adt(tcx, list));
});
```

`carries_wiring` holds only for a type with an entry. An entry for one instance of a generic type
counts for all of them. `is_context_adt` also takes any struct, enum, or union of the program, with
wiring or without. A type of another crate needs an entry, which keeps `Vec` out here. `wired_types`
lists each type with a table of its own. `is_provider_struct` recognizes a type that the program
implements a provider trait for.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
