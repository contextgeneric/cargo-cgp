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

The crate links the compiler, so it builds only with the nightly that the repository pins, and a
test that uses it needs `#![feature(rustc_private)]`. It serves this repository's tests alone and is
not published.
