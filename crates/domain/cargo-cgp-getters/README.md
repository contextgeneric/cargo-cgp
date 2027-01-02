[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-getters.svg)](https://crates.io/crates/cargo-cgp-getters)
[![Docs.rs](https://docs.rs/cargo-cgp-getters/badge.svg)](https://docs.rs/cargo-cgp-getters)

# cargo-cgp-getters

**The mistakes in a CGP getter trait, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's
error toolchain, reports them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and a getter
trait reads a field from any type that has it. A getter that returns its field by value copies it,
so the field's type must be `Copy`. Otherwise, the compiler names only the type, at the macro's
attribute. `cargo-cgp` names each such getter and the reference to return instead. This crate holds
that mistake with its code, message, and suggested fixes:

```rust
use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_getters::{
    GetterParam, GetterReturnsNonCopy, HelpGetterReturnsNonCopy, OwnedGetter,
    PlanGetterReturnsNonCopy,
};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass, ClassHelperComponent, ClassPlannerComponent};
use cgp::prelude::*;

/// A context that words this one class of mistake.
struct App;

delegate_components! {
    App {
        ClassPlannerComponent: PlanGetterReturnsNonCopy,
        ClassHelperComponent: HelpGetterReturnsNonCopy,
    }
}

let mistake = GetterReturnsNonCopy {
    getters: vec![OwnedGetter {
        method: "name".to_owned(),
        params: vec![GetterParam {
            name: "self".to_owned(),
            ty: "&Self".to_owned(),
            is_mut_ref: false,
        }],
        return_ty: "String".to_owned(),
        borrow: BorrowShape::Str,
        missing_bounds: Vec::new(),
    }],
};
let plan = App.plan_class(&mistake);

assert_eq!(
    plan.header,
    "[CGP-E071] the getter `name` returns `String` by value, and `String` is not `Copy`",
);
assert_eq!(
    App.class_helps(&mistake),
    ["return a reference, as `fn name(&self) -> &str`"],
);
```

The mistake is a plain struct, and a context chooses the provider that words it.

The crate also decides which getters a compiler error is about. `GetterReturnsNonCopyStage` takes
the errors on a type that is not `Copy`. It reads the error itself first, and then asks about the
program: which methods copy what they return in the code that the macro wrote, what their
parameters are, and whether the returned types are `Copy`. A test can answer that from lists, since
neither the questions nor the answers name a compiler type.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
