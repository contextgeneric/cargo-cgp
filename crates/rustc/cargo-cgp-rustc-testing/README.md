# cargo-cgp-rustc-testing

**What the tests of [`cargo-cgp`](https://crates.io/crates/cargo-cgp) share when they need the
compiler's own types.**

`cargo-cgp` is the error toolchain of Context-Generic Programming (CGP), and the part of it that
links the compiler reads and edits rustc's diagnostics. Many tests of that part need spans, which
point into a source map. `with_source` builds a source map that holds one file and hands it to the
test, with a function that spans a range of the file's bytes:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_testing::with_source;

with_source("struct Rectangle;", |map, span| {
    assert_eq!(map.span_to_snippet(span((7, 16))).as_deref(), Ok("Rectangle"));
});
```

A reader of the compiler's own state, such as the definitions of a crate, needs a whole compilation.
`with_tcx` compiles a source in the test's process, as a library that can use `cgp`, and hands over
the `TyCtxt` once the source has type-checked:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_testing::with_tcx;

with_tcx("use cgp::prelude::*; pub type Height = Symbol!(\"height\");", |tcx| {
    let names: Vec<_> = tcx.hir_free_items().filter_map(|item| {
        tcx.opt_item_name(item.owner_id.to_def_id())
    }).collect();
    assert!(names.iter().any(|name| name.as_str() == "Height"));
});
```

`with_subject` does the same for a test about one type, which the source names `Subject`. It hands
over that type beside the `TyCtxt`, and it imports the prelude of `cgp`:

```rust
#![feature(rustc_private)]

use cargo_cgp_rustc_testing::{trait_named, with_subject};

with_subject("pub trait IsPriced {}", "Subject = Vec<u8>", |tcx, ty, _| {
    assert!(ty.is_adt());
    assert!(trait_named(tcx, "IsPriced").is_local());
});
```

`trait_named` finds a trait of the program by its name, `definition_of` any definition by its path,
and `bound_on` builds the requirement that a type implements a trait. `place_of` finds the place of
a text in the program, as a caret on it would be, and `last_place_of` the last place of one that
stands several times.

`with_tcx` and `with_subject` panic when the source does not compile, so a check cannot be skipped
unseen. A test on a program with a type error calls `with_resolved_tcx`, which stops once the
compiler has resolved the names, and panics only when one does not resolve. A test on such names
calls `with_expanded_tcx`, which stops there too and hands over the `TyCtxt` whether or not the
compiler reported some.

One compilation runs at a time in a process, on two threads. rustc fixes once for the process
whether it runs on threads, so a test that sets its thread-safe mode can share the process, and a
test that needs the other mode cannot. The first compilation has cargo build `cgp`, unless an
earlier run did.

The crate links the compiler, so it builds only with the nightly that the repository pins, and a
test that uses it needs `#![feature(rustc_private)]`. It serves this repository's tests alone and is
not published.
