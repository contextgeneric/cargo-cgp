//! Redirects that a macro of the program writes for two contexts, to a path with a type that
//! nothing declares.
//!
//! The two redirects share the place in the macro's body, and the tool reports the type once, as
//! `[CGP-E044]`. The checks of `Mall` and of `Kiosk` overflow (`E0275`) only because the path holds
//! that type, so the tool drops both errors.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E044

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

macro_rules! wire_path {
    ($context:ident) => {
        delegate_components! {
            $context {
                GreeterComponent => @app.Missing,
                @app.Missing: GreetHello,
            }
        }
    };
}

pub struct Mall;

wire_path!(Mall);

pub struct Kiosk;

wire_path!(Kiosk);

check_components! {
    Mall {
        GreeterComponent,
    }
}

check_components! {
    Kiosk {
        GreeterComponent,
    }
}

fn main() {}
