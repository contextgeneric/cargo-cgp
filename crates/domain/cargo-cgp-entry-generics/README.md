[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-entry-generics.svg)](https://crates.io/crates/cargo-cgp-entry-generics)
[![Docs.rs](https://docs.rs/cargo-cgp-entry-generics/badge.svg)](https://docs.rs/cargo-cgp-entry-generics)

# cargo-cgp-entry-generics

**The mistakes in the generic parameters of a CGP wiring entry, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a type
chooses its implementations in a table called its wiring. An entry can be generic, but its key must
then use each of its parameters. The compiler reports a parameter that the key leaves out on code
that a macro generates. `cargo-cgp` names the entry and the parameter instead. This crate holds
those mistakes with their codes, messages, and suggested fixes: an entry whose key skips a
parameter, a `for` loop whose key skips its variable, and a default registered for a generic
implementation:

```rust
use cargo_cgp_entry_generics::{
    EntryTable, HelpLoopKeyWithoutVariable, LoopKeyWithoutVariable, PlanLoopKeyWithoutVariable,
};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanLoopKeyWithoutVariable,
        ClassHelperComponent: HelpLoopKeyWithoutVariable,
    }
}

let mistake = LoopKeyWithoutVariable {
    table: EntryTable::Context("App".to_owned()),
    variable: "T".to_owned(),
    key: "@app.ShowerComponent.String".to_owned(),
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E017] the `for` loop in the wiring of `App` binds `T`, but its key \
     `@app.ShowerComponent.String` does not use it",
);
assert_eq!(
    App.class_helps(&mistake),
    ["write `T` in the key where the type the loop covers goes"],
);
```

Each class of mistake is a plain struct, and a context chooses the provider that words it.

The crate also decides which of these mistakes a compiler error is about. `LoopKeyStage`,
`GenericDefaultImplStage`, and `EntryParametersStage` each take the errors on a parameter that
nothing determines, and the first of them that recognizes its mistake reports it. A stage reads the
code of an error, and then asks about the program: which generated code declares the parameter,
which parameters the key names, and what the entry maps its key to. A test can answer that from
lists, since neither the questions nor the answers name a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
