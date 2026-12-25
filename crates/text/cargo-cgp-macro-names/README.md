[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-macro-names.svg)](https://crates.io/crates/cargo-cgp-macro-names)
[![Docs.rs](https://docs.rs/cargo-cgp-macro-names/badge.svg)](https://docs.rs/cargo-cgp-macro-names)

# cargo-cgp-macro-names

**The names that CGP's macros generate, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's
error toolchain, recognizes them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and its macros
invent names for the items that they generate, such as `__Context__`. A compiler error may show such
a name, or suggest that you write it, although your source never declares it. This crate recognizes
those names:

```rust
use cargo_cgp_macro_names::{
    dispatch_walk_name, elide_generated_lifetimes, invokes_macro, reserved_names,
};

assert_eq!(reserved_names("`__Context__` and `Person`"), ["__Context__"]);

// A suggestion with a generated lifetime can still be written with the elided one.
let suggested = elide_generated_lifetimes("Cow<'__a__, str>", |_| true);
assert_eq!(suggested.as_deref(), Some("Cow<'_, str>"));

// The walk behind `#[cgp_auto_dispatch]` records its trait and its method.
let walk = dispatch_walk_name("__CgpDispatchWalk__HasArea__area", "__CgpDispatchWalk__");
assert_eq!(walk, Some(("HasArea", "area")));

assert!(invokes_macro("cgp::prelude::check_components", "check_components"));
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
