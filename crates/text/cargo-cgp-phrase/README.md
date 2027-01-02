[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-phrase.svg)](https://crates.io/crates/cargo-cgp-phrase)
[![Docs.rs](https://docs.rs/cargo-cgp-phrase/badge.svg)](https://docs.rs/cargo-cgp-phrase)

# cargo-cgp-phrase

**The phrases that the messages of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, share.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. Several of its messages list
names, state the type that a provider requires, or write a trait with its arguments. This crate
words each of those once, so every message words them alike:

```rust
use cargo_cgp_phrase::{quoted_list, required_type, with_arguments};

let fields = ["width".to_owned(), "height".to_owned()];
assert_eq!(quoted_list(&fields), "`width` and `height`");

// A required type that the wiring decides is shown as written, then as what it reduces to.
let required = required_type("<App as HasDbType>::Db", Some("Postgres"));
assert_eq!(required, "`<App as HasDbType>::Db` (`Postgres`)");

let arguments = ["Rectangle".to_owned()];
assert_eq!(with_arguments("AreaCalculator", &arguments), "AreaCalculator<Rectangle>");
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
