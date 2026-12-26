[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-module-types.svg)](https://crates.io/crates/cargo-cgp-module-types)
[![Docs.rs](https://docs.rs/cargo-cgp-module-types/badge.svg)](https://docs.rs/cargo-cgp-module-types)

# cargo-cgp-module-types

**The mistakes in a use of a `#[cgp_module]`'s type, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, recognizes and words
them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and
`#[cgp_module]` gives a group of functions the types that they share. A struct `Label` of such a
module becomes three items: a hidden `__Label<Name>`, an alias `Label<Context>` of it, and an
associated type `Label` of the module's trait. When a body uses the type in a wrong way, the
compiler's error names these items, and the program has only `Label`. This crate decides which
mistake such an error is about, and says it in the program's own terms.

One is a function that uses `Label` without opening it. The compiler then compares the
associated type with the hidden item, as if they were two types, and the decision needs no more than
its text and a list of the program's module types:

```rust
use cargo_cgp_module_types::{
    ClassifyModuleTypeNotOpen as _, ModuleType, ModuleTypeLister, ModuleTypeListerComponent,
    module_type_not_open_help,
};
use cgp::prelude::*;

pub struct Program;

#[cgp_impl(new ListOneType)]
impl ModuleTypeLister {
    fn module_types(&self) -> Vec<ModuleType> {
        vec![ModuleType {
            name: "Label".to_owned(),
            module_name: "shapes".to_owned(),
            trait_path: "shapes::HasShapeTypes".to_owned(),
            hidden_path: "shapes::__Label".to_owned(),
        }]
    }
}

delegate_components! {
    Program {
        ModuleTypeListerComponent: ListOneType,
    }
}

let mistake = Program.classify_module_type_not_open(
    "&<__Context__ as shapes::HasShapeTypes>::Label",
    "&shapes::__Label<<__Context__ as HasName>::Name>",
);
assert_eq!(
    module_type_not_open_help(&mistake.expect("the two are one type")),
    "open it in the definition's `#[use_type]`, as `#[use_type(HasShapeTypes.{open Label})]`",
);
```

`ModuleTypeNotOpenStage` runs the decision on an error before the other parts of `cargo-cgp` do.
What it asks of the compiler are traits here, such as `CanListModuleTypes`, and
`cargo-cgp-rustc-module-types` answers them for a real program.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
