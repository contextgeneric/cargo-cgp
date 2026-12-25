//! A check entry that names no parameters, for a component whose one parameter is a lifetime.
//!
//! `ReadStatic` serves `'static` alone, so the check at the unit parameters fails. The tool reports
//! `[CGP-E060]` and offers `Life<'static>`, the type by which an entry names a lifetime. A provider
//! for every lifetime would leave nothing to offer.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E060

use cgp::prelude::*;

#[cgp_component(Reader)]
pub trait CanRead<'a> {
    fn read(&self, text: &'a str) -> &'a str;
}

#[cgp_impl(new ReadStatic)]
impl Reader<'static> {
    fn read(&self, text: &'static str) -> &'static str {
        text
    }
}

pub struct App;

delegate_components! {
    App {
        ReaderComponent: ReadStatic,
    }
}

// MISTAKE: the entry names no lifetime, and has to read `ReaderComponent: Life<'static>`.
check_components! {
    App {
        ReaderComponent,
    }
}

fn main() {}
