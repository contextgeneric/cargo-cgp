[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-wiring-key.svg)](https://crates.io/crates/cargo-cgp-wiring-key)
[![Docs.rs](https://docs.rs/cargo-cgp-wiring-key/badge.svg)](https://docs.rs/cargo-cgp-wiring-key)

# cargo-cgp-wiring-key

**The key of a CGP wiring entry, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, names it.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a type
picks its implementations in a table, whose entries each map a key to a provider. When an entry is
missing or two of them collide, `cargo-cgp` names its key. This crate holds the forms that a key
takes, and tells whether you could paste a key into your wiring as the compiler prints it:

```rust
use cargo_cgp_wiring_key::{WiringKey, is_typeable_key};

let component = WiringKey::Component("GreeterComponent".to_owned());
let path = WiringKey::Path("@app.GreeterComponent".to_owned());
assert_ne!(component, path);

assert!(is_typeable_key("@app.GreeterComponent"));
// The compiler leaves out the lifetime that an entry would have to name.
assert!(!is_typeable_key("@ItemEncoderComponent.&u64"));
// The macros read the brackets of an array there as a list of keys.
assert!(!is_typeable_key("@ItemEncoderComponent.[u8; 2]"));
```

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
