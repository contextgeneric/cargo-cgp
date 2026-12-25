[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-strip-paths.svg)](https://crates.io/crates/cargo-cgp-strip-paths)
[![Docs.rs](https://docs.rs/cargo-cgp-strip-paths/badge.svg)](https://docs.rs/cargo-cgp-strip-paths)

# cargo-cgp-strip-paths

**Shortening the paths in a compiler error, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp),
CGP's error toolchain, does.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
rewrites the compiler errors that a mistake in wiring them gives. The compiler can print the names
in such an error with the modules that hold them, which makes a long type harder to read. This crate
leaves out the modules of each path, except where they tell apart two items that share a name:

```rust
use cargo_cgp_strip_paths::{AmbiguousNames, strip_unambiguous_paths};

// The program imports `App` through `use app::*`, and `std::io::Error` is not the only `Error`.
let ambiguous = AmbiguousNames::new([("App".to_owned(), vec!["app::App".to_owned()])], []);

let message = "`cgp::prelude::CanRaiseError<std::io::Error>` for `app::App`";
let stripped = strip_unambiguous_paths(message, &ambiguous);
assert_eq!(stripped.as_deref(), Some("`CanRaiseError<std::io::Error>` for `App`"));
```

A path right after the word `use` keeps its modules, since you would type it as it stands.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
