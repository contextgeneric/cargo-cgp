//! `for` loops that one macro of the program writes for several contexts.
//!
//! The loops share the place of their variables, and the tool reports the first one whose key skips
//! `T`. Of the first macro, the loop of `App` uses `T`, so the `[CGP-E017]` names `Shop`. Both
//! loops of the second macro skip `T`. The report on `Kiosk` stands for both, and the one on `Mall`
//! shows once `Kiosk` is fixed.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E017
//@varies-under-threads: two calls share a place, and the first error to arrive is reported

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

cgp_namespace! {
    new TableA {
        GreeterComponent: GreetHello,
    }
}

macro_rules! wire {
    ($context:ident, $($key:tt)*) => {
        delegate_components! {
            $context {
                for <T, Provider> in TableA {
                    $($key)*: Provider,
                }
            }
        }
    };
}

macro_rules! wire_path {
    ($context:ident, $name:ident) => {
        delegate_components! {
            $context {
                for <T, Provider> in TableA {
                    @app.$name: Provider,
                }
            }
        }
    };
}

pub struct Left;
pub struct Right;

pub struct App;
pub struct Shop;

wire!(App, @app.Left.T);

// MISTAKE: the key does not use `T`.
wire!(Shop, @app.Right);

pub struct Kiosk;
pub struct Mall;

// MISTAKE: neither key uses `T`.
wire_path!(Kiosk, Left);
wire_path!(Mall, Right);

fn main() {}
