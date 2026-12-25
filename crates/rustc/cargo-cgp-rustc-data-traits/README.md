[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-data-traits.svg)](https://crates.io/crates/cargo-cgp-rustc-data-traits)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-data-traits/badge.svg)](https://docs.rs/cargo-cgp-rustc-data-traits)

# cargo-cgp-rustc-data-traits

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, recognizes the
traits of extensible data.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP can build a struct field by
field and take an enum apart variant by variant, through traits that its derives implement. This
crate tells such a trait from any other, and names the derive that a type lacks when it does not
implement one:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_data_traits::{data_derive, is_data_trait};
use cargo_cgp_rustc_testing::{trait_named, with_tcx};

with_tcx("use cgp::prelude::*;", |tcx| {
    let builder = trait_named(tcx, "HasBuilder");
    assert!(is_data_trait(tcx, builder));
    assert_eq!(data_derive(tcx, builder), Some("BuildField"));

    // A cast has an impl for every type with the right fields, so no derive gives it.
    let cast = trait_named(tcx, "CanUpcast");
    assert!(is_data_trait(tcx, cast));
    assert_eq!(data_derive(tcx, cast), None);

    assert!(!is_data_trait(tcx, trait_named(tcx, "Clone")));
});
```

A trait counts by the crate that defines it, so a program's own trait of the same name does not.
`HasField` and the other traits that read or write one field count too, and `is_data_operation`
leaves them out. `is_data_list_recursion` recognizes a requirement by which an operation goes on to
the next field or variant, which a message leaves out.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
