[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-check-tables.svg)](https://crates.io/crates/cargo-cgp-check-tables)
[![Docs.rs](https://docs.rs/cargo-cgp-check-tables/badge.svg)](https://docs.rs/cargo-cgp-check-tables)

# cargo-cgp-check-tables

**The mistakes in a CGP check table, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's
error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a check
table asks the compiler to confirm that a type's wiring provides the traits that it lists. A mistake
in the table itself gives an error about code that the macro generates. `cargo-cgp` names the entry
or the tables instead. This crate holds those mistakes with their codes, messages, and suggested
fixes: an entry whose check conflicts with another one, two tables whose check traits share a name,
an entry that leaves out the parameters of its component, and an entry that names no component:

```rust
use cargo_cgp_check_tables::{
    CheckConflict, CheckForm, DuplicateCheck, HelpDuplicateCheck, PlanDuplicateCheck,
};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanDuplicateCheck,
        ClassHelperComponent: HelpDuplicateCheck,
    }
}

let mistake = DuplicateCheck {
    context: "App".to_owned(),
    entry: "GreeterComponent".to_owned(),
    form: CheckForm::CheckComponents,
    conflict: CheckConflict::Repeated { times: 2 },
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E015] `check_components!` checks `GreeterComponent` twice for `App`",
);
assert_eq!(
    App.class_helps(&mistake),
    ["remove one of the two `GreeterComponent` entries"],
);
```

Each class of mistake is a plain struct, and a context chooses the provider that words it.

The crate also decides which of these mistakes a compiler error is about. `DuplicateCheckStage`
takes the errors on conflicting impls, and `DuplicateCheckTraitStage` those on a repeated name.
`CheckAtUnitParametersStage` and `CheckOfNonComponentStage` take those on a requirement that does
not hold. Each reads the code of an error, and then asks about the program: which macro wrote a
definition, which checks stand at the place of an error, whether an entry is wired, or wired twice,
whether `()` can be a component's parameters, and at which parameters a check would pass. A test can
answer that from lists, since neither the questions nor the answers name a compiler type.

An entry listed twice in a `delegate_and_check_components!` table is also wired twice. Its
conflicting checks only repeat that mistake, so `DuplicateCheckStage` drops the error on them. It
reports the conflict where the entry is wired once, as when one attribute names a parameter twice.
It leaves a conflict between checks that the program writes itself, since no table is at fault
there.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
