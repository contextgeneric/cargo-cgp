[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-handle.svg)](https://crates.io/crates/cargo-cgp-rustc-handle)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-handle/badge.svg)](https://docs.rs/cargo-cgp-rustc-handle)

# cargo-cgp-rustc-handle

**The compiler, as the parts of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, that read a program reach it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. It finds the mistake by asking the
compiler about the program. The code that decides asks its questions through traits, most of which
are in `cargo-cgp-facts`, and the crates that link the compiler have providers that answer them.
This crate is what those crates share. `HasTcx` gives a provider the compiler's handle, a `TyCtxt`,
from any context that keeps one in a field `tcx`, so no provider names the context that it serves.

The crate also tells CGP's own items from others. A name alone never decides: `is_cgp_item` compares
the crate that defines the item too, so a trait of yours that is called `HasField` is not taken for
CGP's:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_handle::{find_cgp_trait, is_cgp_item};
use cargo_cgp_rustc_testing::with_tcx;

with_tcx("use cgp::prelude::*; pub trait HasField {}", |tcx| {
    let of_cgp = find_cgp_trait(tcx, "HasField", "cgp_field").expect("the program uses CGP");
    assert!(!of_cgp.is_local());

    let mut items = tcx.hir_free_items().map(|item| item.owner_id.to_def_id());
    let of_program = items.find(|&item| {
        tcx.opt_item_name(item).is_some_and(|name| name.as_str() == "HasField")
    });
    assert!(!is_cgp_item(tcx, of_program.expect("the own trait"), "HasField", "cgp_field"));
});
```

`crate_uses_cgp` says whether the program uses CGP at all, or nothing while the compiler is still
resolving names, when the question itself could make it panic. The other providers answer what the
handle knows at once: the name and the place of a definition, the name of a type, the bytes and the
text of a place in the source, the parameters of a trait, and the parts of a bound. `trait_name`
writes a trait as a message does, with its module where another item has the same name.
`trait_path_named` writes one with its arguments, as a bound does, by a name of the caller's choice.
`RustcFactTypes` names the compiler's types. A function that has the handle and no context gives its
results over them, and a context that joins `DefaultNamespace` takes its own from there, with the
entry `@cargo_cgp.facts.types: RustcFactTypes<'tcx>`.
`trait_ref_outside_binder` takes a bound such as `for<'a> App: CanRead<'a>` out of its `for<'a>`,
without the lifetime, since the solver panics on one that has left it.
`is_local_to_orphan_rule` says whether Rust's orphan rule takes a type as one of your crate, as it does
for a `Box` of your struct.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
