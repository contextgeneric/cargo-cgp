[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-keys.svg)](https://crates.io/crates/cargo-cgp-rustc-keys)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-keys/badge.svg)](https://docs.rs/cargo-cgp-rustc-keys)

# cargo-cgp-rustc-keys

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, names the entries of
a wiring table.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. An entry of the wiring maps a key
to a provider, or redirects it to a path. The compiler sees each of these as a type. This crate
writes them back as the entry does:

```rust
#![feature(rustc_private)]

extern crate rustc_middle;

use cargo_cgp_rustc_keys::{describe_key, redirect_path};
use cargo_cgp_rustc_testing::with_subject;
use cargo_cgp_wiring_key::WiringKey;
use rustc_middle::ty::print::with_forced_trimmed_paths;

with_subject("", "Subject = Path!(@shop.String)", |tcx, key, alias| {
    let described = with_forced_trimmed_paths!(describe_key(tcx, key, alias));
    assert_eq!(described, Some(WiringKey::Path("@shop.String".to_owned())));
});

let program = "use cgp::core::component::RedirectLookup; pub struct App;";
let redirect = "Subject = RedirectLookup<App, Path!(@shop.String)>";
with_subject(program, redirect, |tcx, delegate, _| {
    let path = with_forced_trimmed_paths!(redirect_path(tcx, delegate));
    assert_eq!(path.as_deref(), Some("@shop.String"));
});
```

A key is a component, a path, another type, or one for every key, which is named by the trait that
bounds it. An ordinary type with a type parameter inside it has no wording, while a path shows the
parameter by its name. The path of a redirect leaves out the parameter that a macro adds at its end.

Types print with the paths that the caller has chosen. The providers that are named for a type's own
name choose the short form themselves, since the first print of a shortest path takes a lock that is
held while the compiler emits a diagnostic.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
