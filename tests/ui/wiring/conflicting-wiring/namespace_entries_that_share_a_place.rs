//! Conflicts of a namespace's entry that shares its place with entries of other namespaces.
//!
//! A macro of the program writes its entries at one place, so the caret does not tell which of them
//! collides. The tool takes the first one there, whatever the error is about.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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

#[cgp_impl(new GreetBye)]
impl Greeter {
    fn greet(&self) -> String {
        "bye".to_owned()
    }
}

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self) -> String;
}

macro_rules! register {
    ($namespace:ident, $key:ident) => {
        cgp_namespace! {
            $namespace {
                GreeterComponent: GreetHello,
                @app.$key: GreetHello,
            }
        }
    };
}

cgp_namespace! {
    new ShopNamespace {
        WaverComponent: GreetHello,
    }
}

cgp_namespace! {
    new MallNamespace {
        WaverComponent: GreetHello,
    }
}

register!(ShopNamespace, one);

cgp_namespace! {
    MallNamespace {
        GreeterComponent: GreetHello,
        @app.two: GreetBye,
    }
}

// MISTAKE: the block above registers both keys in `MallNamespace` already.
register!(MallNamespace, two);

macro_rules! register_twice {
    ($($key:ident)*) => {
        cgp_namespace! {
            ShopNamespace {
                $( @shop.$key: GreetHello, )*
            }
        }
    };
}

// MISTAKE: the list has `one` twice.
register_twice!(two one one);

fn main() {}
