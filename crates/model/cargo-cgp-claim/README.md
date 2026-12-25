[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-claim.svg)](https://crates.io/crates/cargo-cgp-claim)
[![Docs.rs](https://docs.rs/cargo-cgp-claim/badge.svg)](https://docs.rs/cargo-cgp-claim)

# cargo-cgp-claim

**What a step of [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, does with
a compiler error: leave it, rewrite it, or drop it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. It passes each error to a list of
handlers. A handler returns `None` for an error that is not its own, so the next one is asked. For
its own error, it returns a `Claim`: the new report, or that the error only repeats another one and
should be dropped:

```rust
use cargo_cgp_claim::Claim;

/// Drops the compiler's closing line, which repeats what the errors above it say.
fn closing_line(message: &str) -> Option<Claim<String>> {
    message.starts_with("aborting due to").then_some(Claim::Drop)
}

/// Words a missing field.
fn missing_field(message: &str) -> Option<Claim<String>> {
    let (name, _) = message.strip_prefix("no field `")?.split_once('`')?;
    Some(Claim::Take(format!("missing field `{name}`")))
}

let handle = |message| closing_line(message).or_else(|| missing_field(message));

assert_eq!(handle("aborting due to 2 previous errors"), Some(Claim::Drop));
assert_eq!(
    handle("no field `height` on type `Rectangle`"),
    Some(Claim::Take("missing field `height`".to_owned())),
);
assert_eq!(handle("mismatched types"), None);
```

The crate also has `FirstTake`, which names a list of handlers that are CGP providers and are tried
in order. A handler need not take a whole error. `cargo-cgp` also passes each requirement that a
program fails to meet to such a list, to find what kind of cause it is.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
