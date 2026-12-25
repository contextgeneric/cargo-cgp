[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-handshake.svg)](https://crates.io/crates/cargo-cgp-handshake)
[![Docs.rs](https://docs.rs/cargo-cgp-handshake/badge.svg)](https://docs.rs/cargo-cgp-handshake)

# cargo-cgp-handshake

**What the two binaries of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain,
agree on.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. It does so with two programs. The
front end is the cargo subcommand that you run, and the driver takes the place of `rustc` for the
crates of your workspace. They are separate processes, so whatever one of them tells the other needs
a spelling that both know. This crate holds the names that the tool made up for that purpose, which
are an environment variable and two flags. It also writes and reads the text that the driver prints
for `--version`, so that both programs take it from one place:

```rust
use cargo_cgp_handshake::{DriverVersion, EXPAND_FLAG, parse_driver_version, version_record};

// The front end asks the driver for an expansion with this flag.
assert_eq!(format!("{EXPAND_FLAG}=/tmp/out.rs"), "--cgp-expand=/tmp/out.rs");

// Before a check, it asks the driver which release it is, and which compiler built it.
let version = DriverVersion {
    tool_version: "0.1.0".to_owned(),
    built_against_rustc: "rustc 1.102.0-nightly (781473635 2026-12-17)".to_owned(),
};
let answer = version_record(&version, "nightly-2026-12-18");
assert_eq!(
    answer,
    "cargo-cgp-driver 0.1.0
pinned-toolchain: nightly-2026-12-18
built-against-rustc: rustc 1.102.0-nightly (781473635 2026-12-17)"
);
assert_eq!(parse_driver_version(&answer), Some(version));
```

The front end refuses a driver whose answer does not match its own release and the installed
toolchain, because the two programs are released together and a driver needs the compiler that built
it. The crate also names the variable that turns this check off, which the tool's own test harness
sets.

The crate has no dependencies and links no compiler internals, so it builds and tests on any
toolchain. It is published so that both programs can depend on it. Its API serves them alone, so it
may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
