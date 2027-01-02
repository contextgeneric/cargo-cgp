//! Provider headers for a component whose key takes a lifetime, alone and beside a type.
//!
//! The macro derives each key without its parameters. rustc reports a missing lifetime as an
//! `E0726`, whose suggestion of `Reader<'_><'a>` is no Rust, and the missing type of
//! `ScannerComponent<'a, Source>` as an `E0107` at the same name. Each header gives one
//! `[CGP-E070]`, whose `help` names the key in the attribute with the header's arguments.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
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
