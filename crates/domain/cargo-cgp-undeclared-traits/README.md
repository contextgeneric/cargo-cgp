[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-undeclared-traits.svg)](https://crates.io/crates/cargo-cgp-undeclared-traits)
[![Docs.rs](https://docs.rs/cargo-cgp-undeclared-traits/badge.svg)](https://docs.rs/cargo-cgp-undeclared-traits)

# cargo-cgp-undeclared-traits

**The traits that CGP code uses without declaring them, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and an
implementation declares the traits that it needs from the type it runs on. The compiler reports a
call of an undeclared trait on a type that a macro generates. `cargo-cgp` names the trait and the
attribute that declares it. This crate holds that mistake with its code, message, and suggested fix.
It also holds the same mistake for an inner provider, which a provider calls without importing it:

```rust
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_undeclared_traits::{HelpUndeclaredTrait, PlanUndeclaredTrait, UndeclaredTrait};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanUndeclaredTrait,
        ClassHelperComponent: HelpUndeclaredTrait,
    }
}

let mistake = UndeclaredTrait {
    trait_name: "GetCount".to_owned(),
    bound: Some("GetCount".to_owned()),
    unresolved: Vec::new(),
    is_advisable: true,
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E030] the trait `GetCount` is used but not declared as a dependency",
);
assert_eq!(
    App.class_helps(&mistake),
    ["declare it as a dependency with `#[uses(GetCount)]`"],
);
```

A message has no help when the tool cannot write the bound to declare, or when the trait's name is
not in scope where the attribute would stand. It has none either for a provider that calls the
component it implements, since the declared bound would lead back to the provider. Each class of
mistake is a plain struct, and a context chooses the provider that words it.

The crate also decides which of these mistakes a compiler error is about. `UndeclaredTraitStage`
takes the errors on a call of an undeclared trait, and `MissingUseProviderStage` those on an inner
provider. Each reads the error itself first, such as the type that the failing call is on. It then
asks about the program: which call stands where the error points, which traits have a function of
that name, which of them are in scope, and which bounds the implementation around it declares. A
test can answer that from lists, since neither the questions nor the answers name a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
