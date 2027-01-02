[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-spine.svg)](https://crates.io/crates/cargo-cgp-rustc-spine)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-spine/badge.svg)](https://docs.rs/cargo-cgp-rustc-spine)

# cargo-cgp-rustc-spine

**What a name or a path that CGP writes as a type says, for
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. CGP writes the name of a field as
a type, such as `Symbol!("height")`, and the compiler shows it as a chain of its characters. This
crate reads such a type back from the compiler:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_spine::decode_symbol;
use cargo_cgp_rustc_testing::with_subject;

with_subject("", "Subject = Symbol!(\"height\")", |tcx, ty, _| {
    assert_eq!(decode_symbol(tcx, ty).as_deref(), Some("height"));
});
```

A type that only looks like a symbol has no name: one of another crate, one whose length differs
from its characters, or one with a parameter in it. `decode_index` reads the position of a field in
a tuple in the same way. `path_cons_parts` takes the first segment off a path that `Path!` writes,
and `is_nil` tells what ends one. `trim_unknown_path_tail` leaves out the last segments of a path
when a call does not settle them, so that a message names only what a program can write.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
