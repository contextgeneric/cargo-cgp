//! Redirects that a macro of the program writes for two contexts, to a path with a type that
//! nothing declares.
//!
//! The two redirects share the place in the macro's body, so the tool reads their errors as one
//! entry's and reports the first alone. It expects the overflow (`E0275`) of the last context
//! alone, so the check of `Mall` keeps its own.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
