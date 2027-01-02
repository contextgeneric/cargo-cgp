[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-check-anchors.svg)](https://crates.io/crates/cargo-cgp-rustc-check-anchors)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-check-anchors/badge.svg)](https://docs.rs/cargo-cgp-rustc-check-anchors)

# cargo-cgp-rustc-check-anchors

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, finds what failed
from the entry that an error points at.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A check of the wiring fails at the
entry that lists the component. The macro writes an impl for each entry, so this crate reads from it
which requirement the entry stands for:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_check_anchors::check_entry_obligation;
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_testing::{trait_named, with_subject};

let program = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_impl(new GreetHello)]
    impl Greeter { fn greet(&self) {} }
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHello } }
    check_components! { App { GreeterComponent } }
";

with_subject(program, "Subject = App", |tcx, app, _| {
    let check = tcx.all_impls(trait_named(tcx, "__CheckApp")).next().expect("the entry's impl");
    let entry = impl_self_ty_span(tcx, check).expect("the place of the entry");
    let required = check_entry_obligation(tcx, entry).expect("a requirement").skip_binder();
    assert_eq!(required.self_ty(), app);
    assert_eq!(required.def_id(), trait_named(tcx, "CanGreet"));
});
```

`CheckEntry` walks from that requirement to the cause. `ProviderCheck` does the same for an entry
that lists a provider to check, and starts at that provider. `ForwardingEntry` reads an entry of the
wiring itself, which forwards a component to a table without an entry for it.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
