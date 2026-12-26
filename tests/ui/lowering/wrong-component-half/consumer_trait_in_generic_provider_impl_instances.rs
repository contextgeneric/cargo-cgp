//! A `#[cgp_impl]` header that names the consumer trait, for a provider with a lifetime and two
//! types, wired alone and inside another provider.
//!
//! The header is `[CGP-E032]`. The check of `App` fails for that alone, so the tool drops it.
//! `Nested` has no field `name` either, which stays once the header is fixed, so its check has a
//! report. Beside the missing field stands a second cause, the `AsRef<str>` bound on the type of
//! that field, which goes away with the field.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E110 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetNamed<'a, T, U>)]
impl<'a, T: 'a, U> CanGreet {
    fn greet(&self, #[implicit] name: &str) {
        println!("{name}");
    }
}

#[cgp_impl(new GreetTwice<Inner>)]
#[use_provider(Inner: Greeter)]
impl<Inner> Greeter {
    fn greet(&self) {
        Inner::greet(self);
        Inner::greet(self);
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetNamed<'static, u8, Vec<u8>>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

pub struct Nested;

delegate_components! {
    Nested {
        GreeterComponent: GreetTwice<GreetNamed<'static, u8, u8>>,
    }
}

check_components! {
    Nested {
        GreeterComponent,
    }
}

fn main() {}
