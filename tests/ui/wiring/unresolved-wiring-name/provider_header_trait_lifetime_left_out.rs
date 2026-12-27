//! Provider headers that leave out a lifetime of the provider trait itself.
//!
//! `impl Reader` lacks the trait's `'a`, while `ReaderComponent` takes no parameter. The `E0726` is
//! then about the trait, so it is no `[CGP-E070]`. rustc puts it on the attribute, and suggests to
//! edit the attribute into `#'_, [cgp_impl(…)]`. That is no Rust, so the tool drops the suggestion.
//! `impl Scanner` lacks the lifetime of the key `ScannerComponent<'a>` too, and that second
//! `E0726`, on the trait's name, is a `[CGP-E070]`. Its `help` keeps the key's own name for the
//! lifetime, since the header writes none.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component(Reader)]
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> usize;
}

#[cgp_component {
    name: ScannerComponent<'a>,
    provider: Scanner,
}]
pub trait CanScan<'a> {
    fn scan(&self, source: &'a str) -> usize;
}

#[cgp_impl(new ReadLength)]
impl Reader {
    fn read(&self, source: &str) -> usize {
        source.len()
    }
}

#[cgp_impl(new ScanLength)]
impl Scanner {
    fn scan(&self, source: &str) -> usize {
        source.len()
    }
}

fn main() {}
