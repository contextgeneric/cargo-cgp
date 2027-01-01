[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-wiring-names.svg)](https://crates.io/crates/cargo-cgp-wiring-names)
[![Docs.rs](https://docs.rs/cargo-cgp-wiring-names/badge.svg)](https://docs.rs/cargo-cgp-wiring-names)

# cargo-cgp-wiring-names

**The names in CGP wiring that do not resolve, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp),
CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a type
chooses its implementations in a table called its wiring. Its entries name components and providers,
and the compiler reports a wrong name without its place in the wiring. `cargo-cgp` says what is
wrong with the name, and gives the right one where it can. This crate holds those mistakes with
their codes and messages. A key may name a trait in place of its component, a component that is not
in scope, or none at all. A provider, or a type in a path, may never be declared. The header of a
provider may also derive a component that its module lacks, or one whose name differs:

```rust
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_wiring_names::{ConsumerTraitAsKey, HelpConsumerTraitAsKey, PlanConsumerTraitAsKey};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanConsumerTraitAsKey,
        ClassHelperComponent: HelpConsumerTraitAsKey,
    }
}

let mistake = ConsumerTraitAsKey {
    consumer: "CanGreet".to_owned(),
    component: "GreeterComponent".to_owned(),
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E040] the wiring key `CanGreet` is a consumer trait, but a key names a component",
);
assert_eq!(
    App.class_helps(&mistake),
    ["name its component instead: `GreeterComponent`"],
);
```

A wired provider that is not declared has a help only when a similar provider exists, and a type in
a path only when it is a segment by itself. The crate also words the fixes that an editor can apply,
such as the line that imports a component. Each class of mistake is a plain struct, and a context
chooses the provider that words it.

The crate also decides which of these mistakes a compiler error is about. Most wrong names fail
while the compiler resolves names, so `PlanUnresolvedNames` takes those errors together, and says
what to do with each one: reword it, add a fix, or drop it as the result of another. In a `type`
statement, it looks for the name among those of the abstract types first. Stages take the errors
that come later. `ConsumerTraitAsKeyStage` and `DerivedComponentNameStage` each recognize a mistake.
`StatementOnOtherKeyStage` does so for a `type` statement whose key resolves and is not the key of
an abstract type, and it also drops an error that follows from it. `is_unresolved_wiring_overflow`
recognizes an overflow that follows from a wrong name. `DerivedComponentNameStage` also remembers
what the provider lacks for its wrong header, so that a check which fails for that alone is known as
the same mistake. A decision asks about the program: where in the wiring the name is, which
components exist, and what a module imports. A test can answer that from lists, since neither the
questions nor the answers name a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
