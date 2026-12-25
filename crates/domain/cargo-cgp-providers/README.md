[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-providers.svg)](https://crates.io/crates/cargo-cgp-providers)
[![Docs.rs](https://docs.rs/cargo-cgp-providers/badge.svg)](https://docs.rs/cargo-cgp-providers)

# cargo-cgp-providers

**The causes of a CGP error that lie in what a component is wired to, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, words them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, called
providers, and the wiring of a type names the provider for each trait. The named type may be no
provider of that trait, or a provider for other types than the wiring uses it with. An entry written
by hand may also lack the second impl that CGP's macro writes beside it. `cargo-cgp` then says so,
and names what to write where it can. This crate holds those causes with their sentences, codes, and
suggested fixes:

```rust
use cargo_cgp_cause::{
    CanDescribeCause, CanHelpCause, CauseDescriberComponent, CauseHelperComponent, merge_helps,
};
use cargo_cgp_providers::{
    DescribeNotAProvider, HelpNotAProvider, NotAProvider, NotAProviderFix, ProvidedComponent,
};
use cgp::prelude::*;

/// A context that words this one kind of cause.
struct App;

delegate_components! {
    App {
        CauseDescriberComponent: DescribeNotAProvider,
        CauseHelperComponent: HelpNotAProvider,
    }
}

let cause = NotAProvider {
    provider: "SayBye".to_owned(),
    provider_trait: "Greeter".to_owned(),
    fix: NotAProviderFix {
        provides: vec![ProvidedComponent {
            provider_trait: "Farewell".to_owned(),
            component: "FarewellComponent".to_owned(),
        }],
        ..NotAProviderFix::default()
    },
};

assert_eq!(App.cause_code(&cause), "CGP-E115");
assert_eq!(
    App.describe_cause(&cause),
    "`SayBye` is not a provider of `Greeter`",
);
assert_eq!(
    merge_helps([App.cause_helps(&cause)]),
    ["`SayBye` provides `Farewell`: wire it under `FarewellComponent`, or wire a provider of \
      `Greeter` here"],
);
```

It also finds these causes. `CanNameUnmetLookup` names the cause behind a lookup that finds no
entry: a missing entry, a provider for other arguments, a type that is no provider, or no cause at
all. `CanDecideHandWiring` recognizes an entry written by hand. Each asks its context for the facts
about the program that it needs, such as whether an adapter makes a type a provider. The compiler
side of `cargo-cgp` answers them, so this crate never sees a compiler type. Each kind of cause is a
plain struct, and a context chooses the provider that words it.

`cargo-cgp` asks about each kind of cause in turn. `ClassifyUnmetLookup` is the case for every
lookup that finds no entry, as [`cargo-cgp-leaf-case`](https://crates.io/crates/cargo-cgp-leaf-case)
describes. It drops a lookup that is no cause. An entry written by hand has no case, since it shows
in what an impl lacks: only a check that CGP's macros write fails there. `ExplainHandWiring` finds
it.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
