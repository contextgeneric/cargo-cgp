[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-bound-text.svg)](https://crates.io/crates/cargo-cgp-bound-text)
[![Docs.rs](https://docs.rs/cargo-cgp-bound-text/badge.svg)](https://docs.rs/cargo-cgp-bound-text)

# cargo-cgp-bound-text

**Telling whether two bounds in the compiler's text are about the same requirement, for
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, called
providers. One mistake in a provider often gives several compiler errors, and `cargo-cgp` leaves out
those that only repeat it. An error names its unmet bound with the types of one use, while the
mistake is about a bound with parameters. This crate compares the two:

```rust
use cargo_cgp_bound_text::{
    is_bound_of_erased, is_instance_of_bound, is_instance_of_type, is_instance_over_lifetimes,
};

let params = ["T".to_owned(), "C".to_owned()];
let general = "ShowAs<T>: IsProviderFor<ShowerComponent, C, T>";

assert!(is_instance_of_bound(
    "ShowAs<u8>: IsProviderFor<ShowerComponent, App, u8>",
    general,
    &params,
));

// The parameter `T` stands for one type in all of its places.
assert!(!is_instance_of_bound(
    "ShowAs<u8>: IsProviderFor<ShowerComponent, App, u16>",
    general,
    &params,
));

// A type alone is compared in the same way.
assert!(is_instance_of_type("App<u8>", "App<T>", &params));

// A bound can also be one case of a bound over every lifetime.
assert!(is_instance_over_lifetimes("App: CanBorrow<'static>", "for<'b> App: CanBorrow<'b>"));

// The tool prints a cause without its lifetimes, and still finds it in the compiler's message.
assert!(is_bound_of_erased("&'static u8: Shown", "&u8: Shown"));
```

An error that is left out by mistake would hide a real problem. In a form of type that the
comparison does not take apart, such as an array, the two texts therefore have to be the same.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
