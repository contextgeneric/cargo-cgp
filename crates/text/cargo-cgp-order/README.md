[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-order.svg)](https://crates.io/crates/cargo-cgp-order)
[![Docs.rs](https://docs.rs/cargo-cgp-order/badge.svg)](https://docs.rs/cargo-cgp-order)

# cargo-cgp-order

**The order of the errors that [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, prints.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. The compiler checks code on
several threads, so its errors can arrive in another order on each run. This crate sorts them by
their place in the source, so that the output does not depend on that order:

```rust
use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_order::{OrderKey, SpanPlace, Spanless, sort_by_order_key};

let key = |message: &str, lo, hi| OrderKey {
    place: Some(SpanPlace { file: "src/main.rs".to_owned(), range: ByteRange { lo, hi } }),
    code: Some("E0277".to_owned()),
    message: message.to_owned(),
    calls: Vec::new(),
    detail: Vec::new(),
};

let arrived = vec![key("later", 40, 50), key("around", 0, 30), key("inner", 10, 20)];
let sorted = sort_by_order_key(arrived, OrderKey::clone, Spanless::InArrivalOrder);

// An error comes before the one around it, and before those further down. Where two calls of one
// macro give errors at one place, `calls` has the places of the calls, which then decide.
let messages: Vec<&str> = sorted.iter().map(|key| key.message.as_str()).collect();
assert_eq!(messages, ["inner", "around", "later"]);
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
