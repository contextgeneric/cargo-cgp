[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-front-end.svg)](https://crates.io/crates/cargo-cgp-front-end)
[![Docs.rs](https://docs.rs/cargo-cgp-front-end/badge.svg)](https://docs.rs/cargo-cgp-front-end)

# cargo-cgp-front-end

**The subcommands of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. The explaining happens in a driver
that takes the place of `rustc`. Before it can, something has to find that driver, check that it
fits the installed compiler, and start cargo so that your own crates go through it. This crate does
that work. It holds the four subcommands: `check` and `expand` launch cargo with the driver, `setup`
installs the driver and its compiler, and `update` moves the whole tool to a newer release.

The `cargo-cgp` binary only hands its arguments over and prints the error that comes back:

```rust
use cargo_cgp_front_end::args::strip_subcommand;
use cargo_cgp_front_end::report::error_report;
use cargo_cgp_front_end::run::dispatch;

// Cargo runs `cargo cgp chekc` as `cargo-cgp cgp chekc`.
let args = strip_subcommand(["cargo-cgp", "cgp", "chekc"].map(String::from), "cgp");
let error = dispatch(&args).unwrap_err();
assert_eq!(
    error_report(&error),
    "error: no such command: `chekc`

help: the commands are `check`, `expand`, `setup`, and `update`"
);
```

The crate links no compiler internals, so it builds on stable Rust 1.96 or newer. The nightly
compiler that the driver needs is installed by `setup`, and its date is built into this crate.

It is published so that `cargo-cgp` can depend on it. Its API serves that binary alone, so it may
change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
