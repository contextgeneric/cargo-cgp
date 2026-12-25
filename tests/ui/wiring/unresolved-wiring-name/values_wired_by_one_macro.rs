//! Entries that a macro of the program writes for two contexts, with a value that nothing declares.
//!
//! The two entries share the place in the macro's body, so the tool reads both errors as one
//! entry's and reports the first alone. It expects the overflow (`E0275`) of the first context
//! alone, so the call on `Shop` keeps its overflow.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E043

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

macro_rules! wire_value {
    ($context:ident) => {
        delegate_components! {
            $context {
                GreeterComponent: GreetHi,
            }
        }
    };
}

pub struct App;

wire_value!(App);

pub struct Shop;

wire_value!(Shop);

fn main() {
    App.greet();
    Shop.greet();
}
