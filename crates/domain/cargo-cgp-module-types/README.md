[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-module-types.svg)](https://crates.io/crates/cargo-cgp-module-types)
[![Docs.rs](https://docs.rs/cargo-cgp-module-types/badge.svg)](https://docs.rs/cargo-cgp-module-types)

# cargo-cgp-module-types

**The mistakes in a use of a `#[cgp_module]`'s type, as
[`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, recognizes and words
them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and
`#[cgp_module]` gives a group of functions the types that they share. A struct `Label` of such a
module `shapes` becomes three items: an inner `shapes_types::Label<Name>`, an alias `Label<Context>`
of it, and an associated type `Label` of the module's trait. When a body uses the type in a wrong
way, the compiler's error names these items, and the program has only `Label`. This crate decides
which mistake such an error is about, and says it in the program's own terms.

A function that uses `Label` without opening it is one of them. The compiler then compares the
associated type with the inner item, as if they were two types, and the decision needs no more than
its text, the contexts of the function, and a list of the program's module types:

```rust
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_module_types::{
    ClassifyModuleTypeNotOpen as _, DefinitionContextReader, DefinitionContextReaderComponent,
    DefinitionContexts, HelpModuleTypeNotOpen, ModuleType, ModuleTypeLister,
    ModuleTypeListerComponent,
};
use cargo_cgp_plan::ClassHelper as _;
use cgp::prelude::*;

pub struct Program;

#[cgp_impl(new ListOneType)]
impl ModuleTypeLister {
    fn module_types(&self) -> Vec<ModuleType> {
        vec![ModuleType {
            name: "Label".to_owned(),
            module_name: "shapes".to_owned(),
            trait_path: "shapes::HasShapeTypes".to_owned(),
            inner_path: "shapes::shapes_types::Label".to_owned(),
        }]
    }
}

#[cgp_impl(new NameTheContext)]
#[use_type(HasSpanType.{Span = &'static str})]
impl DefinitionContextReader {
    fn definition_contexts_at(&self, _caret: Span) -> Option<DefinitionContexts> {
        Some(DefinitionContexts {
            own: Some("__Context__".to_owned()),
            others: Vec::new(),
        })
    }
}

delegate_components! {
    Program {
        SpanTypeProviderComponent: UseType<&'static str>,
        DefinitionContextReaderComponent: NameTheContext,
        ModuleTypeListerComponent: ListOneType,
    }
}

let mistake = Program.classify_module_type_not_open(
    "the call of is_blank",
    "&<__Context__ as shapes::HasShapeTypes>::Label",
    "&shapes::shapes_types::Label<<__Context__ as HasName>::Name>",
);
assert_eq!(
    HelpModuleTypeNotOpen::class_helps(&(), &mistake.expect("the two are one type")),
    ["open it in the definition's `#[use_type]`, as `#[use_type(HasShapeTypes.{open Label})]`"],
);
```

The other mistake is a type that a body names without its context, as `Label::Blank` in place of
`Label::<App>::Blank`. The decision takes the context from the signature around the name, and says
when the call of another macro, such as `matches!`, kept CGP's own macros from writing it.

Each mistake has a stage, `ModuleTypeNotOpenStage` and `ModuleTypeWithoutContextStage`, which
`cargo-cgp` runs on an error before its other parts. What the decisions ask of the compiler are
traits here, such as `CanListModuleTypes`, and `cargo-cgp-rustc-module-types` answers them for a
real program.

The crate links no compiler internals, so it builds and tests on any toolchain. It is published so
that the tool's other crates can depend on it. Its API serves those crates alone, so it may change
in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
