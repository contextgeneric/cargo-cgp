[![Crates.io](https://img.shields.io/crates/v/cargo-cgp-rustc-import-paths.svg)](https://crates.io/crates/cargo-cgp-rustc-import-paths)
[![Docs.rs](https://docs.rs/cargo-cgp-rustc-import-paths/badge.svg)](https://docs.rs/cargo-cgp-rustc-import-paths)

# cargo-cgp-rustc-import-paths

**How [`cargo-cgp`](https://crates.io/crates/cargo-cgp), CGP's error toolchain, writes the `use`
line of a fix.**

Context-Generic Programming (CGP) extends Rust with pluggable trait implementations, and `cargo-cgp`
explains the compiler errors that a mistake in wiring them gives. A fix often names an item that the
program has not imported. The crate that defines the item is often one that the program does not
depend on itself, and re-exports it through another. This crate searches the public modules of the
direct dependencies for the shortest path to it:

```rust
#![feature(rustc_private)]

extern crate rustc_span;

use cargo_cgp_rustc_import_paths::import_path;
use cargo_cgp_rustc_testing::with_subject;
use rustc_span::def_id::CRATE_DEF_ID;

with_subject("", "Subject = UseType<u8>", |tcx, ty, _| {
    let item = ty.ty_adt_def().expect("a struct").did();
    let path = import_path(tcx, item, CRATE_DEF_ID);
    assert_eq!(path.as_deref(), Some("cgp::prelude::UseType"));
});
```

The last argument is the module that needs the import. An item of the program itself has the path of
its declaration, or none where that module cannot see it. The key of an abstract type has the path
beside its trait, although `#[cgp_type]` declares it in a module of its own. The search goes through
a few levels of modules and stops there, so an item that is public only deeper has no path.
`has_one_import_path` tells whether the choice is clear, and `public_dependency_path` searches by a
condition of the caller. `short_names_called` finds the abstract types that a `type` statement can
mean by a name such as `Scalar`.

A program may also have imported the item already, under a name of its own choice. `name_in_module`
finds the name that a module has for an item, whether a `use` writes it or a glob brings it in.
`is_in_scope_as` tells whether a given name stands for the item where a definition is declared, and
looks at the blocks around the definition too. `is_name_taken` tells whether a module has a name for
anything at all, since an import under that name would then conflict or hide something.

The crate links the compiler's own libraries, so it builds only with the nightly toolchain that
`cargo-cgp` pins, with its `rustc-dev` component. The example above also uses
`cargo-cgp-rustc-testing`, which holds what the tests of the tool share and is not published. This
crate is published so that the tool's other crates can depend on it. Its API serves those crates
alone, so it may change in any release. To read CGP's errors this way, install `cargo-cgp` instead.

The [CGP website](https://contextgeneric.dev/) explains how to
[read `cargo-cgp`'s output](https://contextgeneric.dev/docs/tooling/cargo-cgp/reading-output), and
teaches CGP itself.
