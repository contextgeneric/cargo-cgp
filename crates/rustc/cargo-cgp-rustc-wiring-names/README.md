[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-wiring-names.svg)](https://crates.io/crates/cargo-cgp-rustc-wiring-names)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-wiring-names/badge.svg)](https://docs.rs/cargo-cgp-rustc-wiring-names)

# cargo-cgp-rustc-wiring-names

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a wiring name that does not resolve.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The compiler looks up every name
before it reads the wiring, so its error on a wrong name cannot say what the name is for. The crate
`cargo-cgp-wiring-names` decides that without the compiler. It asks a context for each fact that it
needs. The providers here answer from the compiler, for any context that holds the compiler's
handle. This one tells which place in the wiring a name has:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_facts::{DefIdTypeProviderComponent, SpanTypeProviderComponent};
use cargo_cgp_rustc_testing::{last_place_of, with_expanded_tcx};
use cargo_cgp_rustc_wiring_names::ReadSlotsFromHir;
use cargo_cgp_wiring_names::{CanListNameSlots as _, NameSlot, NameSlotListerComponent};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        DefIdTypeProviderComponent: UseType<DefId>,
        SpanTypeProviderComponent: UseType<Span>,
        NameSlotListerComponent: ReadSlotsFromHir,
    }
}

// Nothing declares `GreetHallo`.
let program = "
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct App;
    delegate_components! { App { GreeterComponent: GreetHallo } }
";

with_expanded_tcx(program, |tcx| {
    let caret = last_place_of(tcx, program, "GreetHallo");
    let slots = Cx { tcx }.name_slots_at(caret);
    assert!(matches!(slots[..], [NameSlot::<Cx<'_>>::Value { .. }]));
});
```

The other providers find the components, the traits, and the types that a program could have meant,
and the place of a line or an attribute that would repair it. They read the program's source and
what the compiler knows of each definition.

The crate also has two passes, which go over the errors that wait in the buffer once every name has
been looked up. One uses the decision, and rewords the errors on names that wiring gave. The other
rewords the error on a provider's header that names its component without the lifetimes it takes.

`WiringNameReaders` holds the answers to the questions that `cargo-cgp-wiring-names` defines. A
context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.wiring_names: WiringNameReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
