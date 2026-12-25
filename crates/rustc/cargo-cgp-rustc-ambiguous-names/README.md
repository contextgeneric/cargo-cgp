[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-ambiguous-names.svg)](https://crates.io/crates/cargo-cgp-rustc-ambiguous-names)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-ambiguous-names/badge.svg)](https://docs.rs/cargo-cgp-rustc-ambiguous-names)

# cargo-cgp-rustc-ambiguous-names

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, knows which type
names need their module in a message.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A message is easier to read when a
type stands without its module, as `Coin` does for `shop::Coin`. The compiler already shortens a
name that only one item has, but it keeps the module of a name that the program imports with a `*`.
This crate reads those imports, so that a message can shorten such a name too:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_ambiguous_names::ambiguous_type_names;
use cargo_cgp_rustc_testing::with_tcx;

let program = "
    pub mod shop { pub struct Coin; }
    pub mod bank { pub struct Coin; }
    pub use shop::*;
    pub fn pay(_coin: Coin) {}
";

with_tcx(program, |tcx| {
    let names = ambiguous_type_names(tcx, true).expect("the names are resolved");
    // `Coin` alone means the one of `shop` here, so only the other needs its module.
    assert!(!names.keeps_qualifier("shop::Coin", "Coin"));
    assert!(names.keeps_qualifier("bank::Coin", "Coin"));
});
```

The answer is there only once the compiler has resolved the names of the program. Its second
argument says whether the items behind each `*` can be read, which needs a later phase still.
Without them, a name that such an import brings in is always shortened.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
