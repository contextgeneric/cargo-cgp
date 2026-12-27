[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-undeclared-requirements.svg)](https://crates.io/crates/cargo-cgp-undeclared-requirements)
[![Docs.rs](https://docs.rs/cargo-cgp-undeclared-requirements/badge.svg)](https://docs.rs/cargo-cgp-undeclared-requirements)

# cargo-cgp-undeclared-requirements

**The requirements and types that a CGP definition does not declare, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a trait can
require more of the type that an implementation runs on. Each implementation must then declare the
same requirement. It must also import each abstract type that it uses. `cargo-cgp` names what is
missing and the attribute that declares it. This crate holds both mistakes with their codes,
messages, and suggested fixes. It also words the help on an import that misspells its type, and
reads the names out of the compiler's message about one:

```rust
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_undeclared_requirements::{
    HelpUnimportedAbstractType, PlanUnimportedAbstractType, UnimportedAbstractType,
};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanUnimportedAbstractType,
        ClassHelperComponent: HelpUnimportedAbstractType,
    }
}

let mistake = UnimportedAbstractType {
    type_name: "Error".to_owned(),
    trait_name: "HasErrorType".to_owned(),
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E035] the abstract type `Error` is used but not imported",
);
assert_eq!(
    App.class_helps(&mistake),
    ["import it with `#[use_type(HasErrorType.Error)]`"],
);
```

Each class of mistake is a plain struct, and a context chooses the provider that words it.

The crate also decides which of these mistakes a compiler error is about.
`UndeclaredRequirementStage` takes the errors on a requirement that an implementation does not
declare, and `UnimportedAbstractTypeStage` those on a type that it does not import. The two share
what they remember, since an import can also meet the requirement for the same type, and one report
then covers both. `IllFormedTypeStage` drops the errors on a type that follow from such a report.
`ClassifyUseTypeMisspelling` finds the type that a misspelled import means. Each asks about the
program: which definition stands where the error points, what its component requires, and which
trait declares a type of that name. A test can answer that from lists, since neither the questions
nor the answers name a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
