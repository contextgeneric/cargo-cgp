[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-candidate-list.svg)](https://crates.io/crates/cargo-cgp-candidate-list)
[![Docs.rs](https://docs.rs/cargo-cgp-candidate-list/badge.svg)](https://docs.rs/cargo-cgp-candidate-list)

# cargo-cgp-candidate-list

**The length of the implementor lists in the errors of
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a CGP crate
can hold hundreds of implementations of one trait. When a bound on such a trait fails, the compiler
lists the types that do implement it. It usually stops after eight, but `cargo-cgp` runs it in its
verbose mode, where the list names every type. This crate cuts the list back to its usual length:

```rust
use cargo_cgp_candidate_list::bound_candidate_list;

let mut help = "the following other types implement trait `Greeter<Context>`:".to_owned();
for index in 0..12 {
    help.push_str(&format!("\n  `Greet{index}` implements `Greeter<Context>`"));
}

let bounded = bound_candidate_list(&help).unwrap();
assert!(bounded.contains("`Greet7`") && !bounded.contains("`Greet8`"));
assert!(bounded.ends_with("\nand 4 others"));
```

A list that the compiler would print whole stays as it is.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
