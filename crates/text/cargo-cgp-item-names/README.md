[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-item-names.svg)](https://crates.io/crates/cargo-cgp-item-names)
[![Docs.rs](https://docs.rs/cargo-cgp-item-names/badge.svg)](https://docs.rs/cargo-cgp-item-names)

# cargo-cgp-item-names

**The names of CGP's crates, items, and macros, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, looks for them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. To do so, it must find CGP's own
items in the program that it checks. Where it can ask the compiler about a trait or a type, it
compares both the name and the crate that defines the item, so that one of yours with the same name
is not taken for CGP's. In the text of a message, it has only the name to go by. This crate holds
those names:

```rust
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DATA_DERIVES, IS_PROVIDER_FOR_TRAIT};

// The trait that every provider trait builds on, and the crate that defines it.
assert_eq!(IS_PROVIDER_FOR_TRAIT, "IsProviderFor");
assert_eq!(CGP_COMPONENT_CRATE, "cgp_component");

// The derive that a type lacks when it does not implement an extensible-data trait.
let derive = DATA_DERIVES.iter().find(|(name, _)| *name == "HasBuilder");
assert_eq!(derive, Some(&("HasBuilder", "BuildField")));
```

Some of CGP's names depend on a program. `#[cgp_type]` writes a module for each abstract type, such
as `scalar_type_provider` for `Scalar`, and `is_short_name_path` tells whether two names belong
together that way.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
