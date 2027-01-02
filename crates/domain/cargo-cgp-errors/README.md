[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-errors.svg)](https://crates.io/crates/cargo-cgp-errors)
[![Docs.rs](https://docs.rs/cargo-cgp-errors/badge.svg)](https://docs.rs/cargo-cgp-errors)

# cargo-cgp-errors

**The causes of a CGP error that lie in a source error, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and it lets a
type choose how it turns an error of another library into its own. Some ways need to know what kind
of error the source is. A type outside Rust's `Error` trait says so only when its own crate declares
its kind. When neither holds, `cargo-cgp` names the source, and each way to raise it that it can
confirm. It also names a type without a kind where other code asks for one, such as a function that
logs each error. This crate holds that cause with its sentence, code, and suggested fixes:

```rust
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cargo_cgp_errors::{
    DescribeSourceWithoutErrorKind, ErrorKindFix, HelpSourceWithoutErrorKind,
    SourceWithoutErrorKind,
};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribeSourceWithoutErrorKind,
        CauseHelperComponent: HelpSourceWithoutErrorKind,
    }
}

let cause = SourceWithoutErrorKind {
    source: "ConfigError".to_owned(),
    context: "App".to_owned(),
    fix: ErrorKindFix {
        local: true,
        ..ErrorKindFix::default()
    },
};

assert_eq!(App.cause_code(&cause), "CGP-E132");
assert_eq!(
    App.describe_cause(&cause),
    "`ConfigError` has no error kind: it does not implement `core::error::Error`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["implement `core::error::Error` for `ConfigError`"],
);
```

It also finds this cause. `CanNameSourceCause` tells such a source from any other type that lacks a
trait, and finds the fixes that hold for it: whether the program can implement the trait, which
trait formats the source, and how the program routes its errors now. Where nothing raises the error,
a `Box` can lack the trait because of the error in it. The cause then names that error. It asks its
context for the facts about the program that it needs, such as the entries of its wiring. The
compiler side of `cargo-cgp` answers them, so this crate never sees a compiler type. Each kind of
cause is a plain struct, and a context chooses the provider that words it.

`cargo-cgp` asks about each kind of cause in turn. `ClassifySource` is the case for this one, as
[`cargo-cgp-leaf-case`](https://crates.io/crates/cargo-cgp-leaf-case) describes.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
