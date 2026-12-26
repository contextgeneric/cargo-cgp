//! Check entries whose key is an associated type, which stands for a component or for another type.
//!
//! The key of `App` is `GreeterComponent`, whose provider reads a field that `App` lacks. The key
//! of `Mall` is `NotAKey`, and nothing says what the one of `Shop` is. The tool says of all three
//! that the check names no component. That is wrong for `App`, whose missing field it hides, and a
//! guess for `Shop`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E062

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("Hello, {name}!");
    }
}

pub struct NotAKey;

pub trait HasKey {
    type Key;
}

impl HasKey for u8 {
    type Key = GreeterComponent;
}

impl HasKey for u16 {
    type Key = NotAKey;
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetName,
    }
}

check_components! {
    App {
        <u8 as HasKey>::Key,
    }
}

pub struct Mall;

check_components! {
    Mall {
        <u16 as HasKey>::Key,
    }
}

pub struct Shop<T>(pub T);

check_components! {
    <T: HasKey> Shop<T> {
        T::Key,
    }
}

fn main() {}
