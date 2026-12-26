[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-module-types.svg)](https://crates.io/crates/cargo-cgp-module-types)
[![Docs.rs](https://docs.rs/cargo-cgp-module-types/badge.svg)](https://docs.rs/cargo-cgp-module-types)

# cargo-cgp-module-types

**The types of a `#[cgp_module]`, as [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error
toolchain, asks the compiler for them.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and
`#[cgp_module]` gives a group of functions the types that they share. A struct `Amount` of such a
module becomes three items: a hidden `__Amount<Quantity>`, an alias `Amount<Context>` of it, and an
associated type `Amount` of the module's trait. When a body uses the type in a wrong way, the
compiler's error names these items, and the program has only `Amount`. This crate says what
`cargo-cgp` has to know to tell that they are one type.

`ModuleType` has the names of one type, and a context answers `CanListModuleTypes` with those of a
whole program. A test can give the list itself, since no answer names a compiler type:

```rust
use cargo_cgp_module_types::{
    CanListModuleTypes as _, ModuleType, ModuleTypeLister, ModuleTypeListerComponent,
};
use cgp::prelude::*;

pub struct Program;

#[cgp_impl(new ListOneType)]
impl ModuleTypeLister {
    fn module_types(&self) -> Vec<ModuleType> {
        vec![ModuleType {
            name: "Amount".to_owned(),
            trait_path: "transfers::Transfers".to_owned(),
            hidden_path: "transfers::__Amount".to_owned(),
        }]
    }
}

delegate_components! {
    Program {
        ModuleTypeListerComponent: ListOneType,
    }
}

let printed = "transfers::__Amount<u64>";
let types = Program.module_types();
let found = types.iter().find(|ty| printed.starts_with(&ty.hidden_path)).expect("a type");
assert_eq!(found.name, "Amount");
```

`CanReadModuleAlias` answers whether an item is the alias of such a type. The answer has the number
of arguments that a path gives the alias after its context.

The crate links no compiler internals, so it builds and tests on any toolchain. The answers for a
real program come from `cargo-cgp-rustc-module-types`. It is published so that the tool's other
crates can depend on it. Its API serves those crates alone, so it may change in any release. To read
CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
