//! A checked provider whose header leaves out its key's lifetime, with a second mistake.
//!
//! `App` meets the provider's needs, so the header is its only mistake, and the check of `App`
//! gives no error of its own. `Robot` also lacks the field `default`, which stays reported beside
//! the `[CGP-E070]` of the header.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E070 CGP-E101 CGP-E102 CGP-E110

use cgp::core::field::types::Life;
use cgp::prelude::*;

#[cgp_component {
    name: ReaderComponent<'a>,
    provider: Reader,
}]
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> &'a str;
}

#[cgp_impl(new ReadText)]
impl<'a> Reader<'a> {
    fn read(&self, source: &'a str, #[implicit] default: &str) -> &'a str {
        println!("the default is {default}");
        source
    }
}

#[derive(HasField)]
pub struct App {
    pub default: String,
}

#[derive(HasField)]
pub struct Robot {
    pub name: String,
}

delegate_components! {
    App {
        <'a> ReaderComponent<'a>: ReadText,
    }
}

delegate_components! {
    Robot {
        <'a> ReaderComponent<'a>: ReadText,
    }
}

check_components! {
    <'a> App {
        ReaderComponent<'a>: Life<'a>,
    }
}

check_components! {
    <'a> Robot {
        ReaderComponent<'a>: Life<'a>,
    }
}

fn main() {}
