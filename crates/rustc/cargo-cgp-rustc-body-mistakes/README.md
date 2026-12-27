[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-body-mistakes.svg)](https://crates.io/crates/cargo-cgp-rustc-body-mistakes)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-body-mistakes/badge.svg)](https://docs.rs/cargo-cgp-rustc-body-mistakes)

# cargo-cgp-rustc-body-mistakes

**What [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, asks the compiler
about a function that handles errors or logs.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. `#[handle_error]` and
`#[handle_log]` rewrite the body of a function, so an error there names types that the body never
does. The crate `cargo-cgp-body-mistakes` decides which call of the body is at fault, without the
compiler. It asks a context for each fact that it needs. The providers here answer from the
compiler, for any context that holds the compiler's handle. This one reads the error that a function
returns:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;
extern crate rustc_span;

use cargo_cgp_body_mistakes::{CanReadReturnedError as _, ReturnedErrorReaderComponent};
use cargo_cgp_facts::{DefIdTypeProviderComponent, TyTypeProviderComponent};
use cargo_cgp_rustc_body_mistakes::ReadSignatureOutput;
use cargo_cgp_rustc_testing::{definition_of, with_tcx};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// The compiler's handle, as a context.
#[derive(HasField)]
pub struct Cx<'tcx> {
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> Cx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        ReturnedErrorReaderComponent: ReadSignatureOutput,
    }
}

let program = "
    pub fn port() -> Result<u16, bool> { Ok(80) }
    pub fn host() -> Option<u32> { None }
";

with_tcx(program, |tcx| {
    let error_of = |name| Cx { tcx }.returned_error(definition_of(tcx, name));
    assert_eq!(error_of("port"), Some(tcx.types.bool));
    assert_eq!(error_of("host"), None);
});
```

Other providers find the `?`s, the calls that raise or wrap an error, and the fields of a log call
at a place. They read the type of an expression from what the source writes, since the compiler
cannot be asked for it while it reports an error. A type that cannot be read this way is left open.

The rest tell which errors the bounds of an impl let it raise, whether a trait is that of CGP's
abstract error, whether a type can be logged or formatted, and whether a type is written as an
associated one.

`BodyMistakeReaders` holds the answers to the questions that `cargo-cgp-body-mistakes` defines. A
context that joins `DefaultNamespace` wires them all with one entry,
`@cargo_cgp.body_mistakes: BodyMistakeReaders`.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
