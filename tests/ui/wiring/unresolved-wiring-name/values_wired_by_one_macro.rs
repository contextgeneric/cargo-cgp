//! Entries that a macro of the program writes for two contexts, with a value that nothing declares.
//!
//! The two entries share the place in the macro's body. Each call of the macro gives a
//! `[CGP-E043]` that names the call. The calls on `App` and on `Shop` overflow (`E0275`) only
//! because the value resolves to nothing, so the tool drops both errors.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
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
