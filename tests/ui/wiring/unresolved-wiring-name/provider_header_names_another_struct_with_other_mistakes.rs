//! Provider headers whose derived component name is another struct of the program, for providers
//! that need something which the context lacks too.
//!
//! Each header is `[CGP-E070]`. The missing field of `GreetWith<u8>`, also inside `GreetTwice`, and
//! the bound that `String` lacks for `ShowAny` are mistakes of their own, and each keeps its
//! report. The check of `ShowAny` for `u8` fails for the header alone, and stays as the
//! `[CGP-E002]` of the text rewrite.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E002 CGP-E070 CGP-E101 CGP-E102 CGP-E110 CGP-E117

use cgp::prelude::*;

#[cgp_component {
    name: GreetKey,
    provider: Greeter,
}]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component {
    name: ShowKey,
    provider: Shower,
}]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

pub struct GreeterComponent;

pub struct ShowerComponent;

#[cgp_impl(new GreetWith<T>)]
impl<T> Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("{name}");
    }
}

#[cgp_impl(new GreetTwice<Inner>: GreetKey)]
#[use_provider(Inner: Greeter)]
impl<Inner> Greeter {
    fn greet(&self) {
        Inner::greet(self);
        Inner::greet(self);
    }
}

#[cgp_impl(new ShowAny)]
impl<Value: Copy> Shower<Value> {
    fn show(&self, _value: Value) {}
}

pub struct App;

delegate_components! {
    App {
        GreetKey: GreetWith<u8>,
        ShowKey: ShowAny,
    }
}

pub struct Shop;

delegate_components! {
    Shop {
        GreetKey: GreetTwice<GreetWith<u8>>,
    }
}

check_components! {
    App {
        GreetKey,
        ShowKey: [u8, String],
    }

    #[check_trait(__CheckShop)]
    Shop {
        GreetKey,
    }
}

fn main() {}
