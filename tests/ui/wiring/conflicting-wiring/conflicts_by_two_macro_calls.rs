//! Conflicts that two calls of one macro of the program give, each for its own namespace or key.
//!
//! Every entry of a macro stands at one place, so several pairs of entries there overlap. The type
//! in rustc's message does not tell them apart: for `ShopNamespace` and `MallNamespace` it is the
//! one key of both, and for `Tower` the one table of both paths. The tool takes the pair whose
//! later entry comes from the macro call that the error is at, so each `[CGP-E010]` names its own
//! namespace or path.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010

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
    new ShopNamespace {}
}

cgp_namespace! {
    new MallNamespace {}
}

macro_rules! register {
    ($namespace:ident) => {
        cgp_namespace! {
            $namespace {
                GreeterComponent: GreetHello,
            }
        }
    };
}

register!(ShopNamespace);
register!(MallNamespace);

// MISTAKE: the macro registers the component in both namespaces already.
register!(ShopNamespace);
register!(MallNamespace);

macro_rules! wire_path {
    ($context:ident, $name:ident) => {
        delegate_components! {
            $context {
                @app.$name: GreetHello,
            }
        }
    };
}

pub struct Tower;

wire_path!(Tower, one);
wire_path!(Tower, two);

// MISTAKE: the macro wires both paths already.
wire_path!(Tower, one);
wire_path!(Tower, two);

fn main() {}
