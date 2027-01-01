[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-wiring-entries.svg)](https://crates.io/crates/cargo-cgp-rustc-wiring-entries)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-wiring-entries/badge.svg)](https://docs.rs/cargo-cgp-rustc-wiring-entries)

# cargo-cgp-rustc-wiring-entries

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reads a wiring
table.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `delegate_components!` wires a
context, and the macro writes an impl for each entry. This crate lists the entries of a table from
those impls, and reads the provider that each names:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_testing::with_subject;
use cargo_cgp_rustc_wiring_entries::{impl_delegate_type, wiring_entries};
use rustc_middle::ty::print::with_forced_trimmed_paths;

let program = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct GreetHello;
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHello } }
";

with_subject(program, "Subject = App", |tcx, app, _| {
    let entry = wiring_entries(tcx, app).next().expect("an entry");
    let provider = impl_delegate_type(tcx, entry.impl_did).expect("a provider");
    let shown = with_forced_trimmed_paths!(format!("{}: {provider}", entry.key));
    assert_eq!(shown, "GreeterComponent: GreetHello");
});
```

An impl that the program wrote by hand counts as an entry too. The entries of one instance of a
generic table leave out those of another, and `may_be_for_type` compares the two types. An entry
that joins a namespace covers every key, and `namespace_delegate` asks the compiler what it maps one
key to. `RecognizeDelegateComponent` tells the trait of all these impls from one of the program with
the same name. `key_of_statement` tells an entry that a `type` statement wrote from any other.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
