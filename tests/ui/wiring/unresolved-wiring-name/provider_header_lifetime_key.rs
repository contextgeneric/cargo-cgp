//! Provider headers for a component whose key takes a lifetime, alone and beside a type.
//!
//! The macro derives each key without its parameters. For `ScannerComponent<'a, Source>`, rustc
//! reports the missing type as an `E0107`, which is `[CGP-E070]`, and the missing lifetime as an
//! `E0726` at the same name, which stays. `ReaderComponent<'a>` gives the `E0726` alone. The tool
//! does not take that code, so rustc's suggestion of `Reader<'_><'a>` stands, which is no Rust.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E070

use cgp::prelude::*;

#[cgp_component {
    name: ScannerComponent<'a, Source>,
    provider: Scanner,
}]
pub trait CanScan<'a, Source> {
    fn scan(&self, source: &'a Source) -> &'a str;
}

#[cgp_component {
    name: ReaderComponent<'a>,
    provider: Reader,
}]
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> &'a str;
}

#[cgp_impl(new ScanNumber)]
impl<'a> Scanner<'a, u32> {
    fn scan(&self, _source: &'a u32) -> &'a str {
        ""
    }
}

#[cgp_impl(new ReadText)]
impl<'a> Reader<'a> {
    fn read(&self, source: &'a str) -> &'a str {
        source
    }
}

fn main() {}
