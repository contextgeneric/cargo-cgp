//! Two conflicting entries that a macro of the program writes at one place.
//!
//! rustc puts both of its labels on the caret then, and the tool finds no second place to compare.
//! It keeps both of rustc's `E0119`s, on `DelegateComponent` and on `IsProviderFor`.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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

macro_rules! wire {
    ($($context:tt)*) => {
        delegate_components! {
            $($context)* {
                GreeterComponent: GreetHello,
            }
        }
    };
}

pub struct Shop;

pub struct App<T>(pub T);

wire!(Shop);
wire!(App<u8>);
wire!(<T> App<Vec<T>>);

// MISTAKE: the macro wires every `App<Vec<T>>`.
wire!(App<Vec<u8>>);

macro_rules! wire_key_twice {
    ($key:ident) => {
        delegate_components! {
            Mall {
                $key: GreetHello,
                $key: GreetBye,
            }
        }
    };
}

pub struct Mall;

// MISTAKE: the macro has two entries for its key.
wire_key_twice!(GreeterComponent);

macro_rules! redirect {
    ($context:ident, $path:ident) => {
        delegate_components! {
            $context {
                GreeterComponent => @app.$path,
            }
        }
    };
}

pub struct Park;

redirect!(Park, first);

// MISTAKE: the macro redirects the component of `Park` already.
redirect!(Park, second);

macro_rules! provide {
    ($provider:ident) => {
        #[cgp_impl($provider)]
        impl Greeter {
            fn greet(&self) -> String {
                "provided".to_owned()
            }
        }
    };
}

pub struct GreetTwice;

provide!(GreetTwice);

// MISTAKE: the macro implements the provider already.
provide!(GreetTwice);

fn main() {}
