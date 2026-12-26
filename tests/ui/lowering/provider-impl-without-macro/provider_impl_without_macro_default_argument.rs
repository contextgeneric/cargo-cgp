//! A provider with a default argument whose impl lacks `#[cgp_provider]`, wired without the
//! argument and checked for two types.
//!
//! The impl is `[CGP-E039]`. `ShowAs` stands for `ShowAs<u8>`, so the check for a `u8` fails for
//! the missing macro alone, and the check for a `u16` fails with the macro too. rustc's text leaves
//! the default argument out, so the tool cannot tell the two apart. Both stay beside the report, as
//! the `[CGP-E002]` of the text rewrite.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002 CGP-E039

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

pub struct ShowAs<Value = u8>(pub Value);

impl<Context, Value> Shower<Context, Value> for ShowAs<Value> {
    fn show(_context: &Context, _value: Value) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowAs,
    }
}

check_components! {
    App {
        ShowerComponent: [
            u8,
            u16,
        ],
    }
}

fn main() {}
