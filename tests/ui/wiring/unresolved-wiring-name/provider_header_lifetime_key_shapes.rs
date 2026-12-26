//! Provider headers in several forms, for components whose keys take lifetimes alone.
//!
//! Two headers name the trait by a path, one of them under `#[cgp_new_provider]`. A key takes two
//! lifetimes, and one macro of the program writes two headers. Each header has to give one
//! `[CGP-E070]`, whose help gives the key the lifetimes that the header writes. The tool does not
//! take the `E0726`, so rustc's suggestions stand.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component {
        name: ReaderComponent<'a>,
        provider: Reader,
    }]
    pub trait CanRead<'a> {
        fn read(&self, source: &'a str) -> &'a str;
    }
}

#[cgp_component {
    name: PickerComponent<'a, 'b>,
    provider: Picker,
}]
pub trait CanPick<'a, 'b> {
    fn pick(&self, first: &'a str, second: &'b str) -> &'a str;
}

#[cgp_impl(new ReadThroughModule)]
impl<'a> parts::Reader<'a> {
    fn read(&self, source: &'a str) -> &'a str {
        source
    }
}

#[cgp_new_provider]
impl<'a, Context> crate::parts::Reader<'a, Context> for ReadByContext {
    fn read(_context: &Context, source: &'a str) -> &'a str {
        source
    }
}

#[cgp_impl(new PickFirst)]
impl<'x> Picker<'x, 'static> {
    fn pick(&self, first: &'x str, _second: &'static str) -> &'x str {
        first
    }
}

macro_rules! pick_by {
    ($provider:ident) => {
        #[cgp_impl(new $provider)]
        impl<'a, 'b> Picker<'a, 'b> {
            fn pick(&self, first: &'a str, _second: &'b str) -> &'a str {
                first
            }
        }
    };
}

pick_by!(PickOnce);
pick_by!(PickAgain);

fn main() {}
