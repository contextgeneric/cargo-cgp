[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-partial.svg)](https://crates.io/crates/cargo-cgp-rustc-partial)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-partial/badge.svg)](https://docs.rs/cargo-cgp-rustc-partial)

# cargo-cgp-rustc-partial

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reads a struct that
is built in part or an enum that is taken apart in part.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP builds a struct one field at a
time through a builder, whose type has a marker for each field. The compiler prints it as
`__PartialPerson<IsPresent, IsNothing>`, which does not name a field. This crate reads the markers
back:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_partial::{partial_value, read_partial};
use cargo_cgp_rustc_solver::projected_type;
use cargo_cgp_rustc_testing::with_subject;

let program = "
    use cgp::core::field::traits::{BuildField, HasBuilder};
    #[derive(CgpData)]
    pub struct Person { pub name: String, pub age: u8 }
    pub type Empty = <Person as HasBuilder>::Builder;
";
let named = "Subject = <Empty as BuildField<Symbol!(\"name\")>>::Output";

with_subject(program, named, |tcx, ty, _| {
    let builder = projected_type(tcx, ty).expect("the builder's type");
    let read = read_partial(tcx, builder).expect("a builder");
    assert_eq!(partial_value(&read).marked, ["name"]);
});
```

An extractor reads the same way, with the variants that it can still yield and how it holds their
values. The whole struct or enum reads as nothing, and so does the builder of a struct without
fields, whose type has no marker. `builder_target` gives the struct that a builder is for.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
