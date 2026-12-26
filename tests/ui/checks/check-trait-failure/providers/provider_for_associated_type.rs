//! Providers whose header takes an associated type, wired where another type is asked for.
//!
//! `ShowOwn` implements `Shower` for `<App as HasValue>::Value`, which is `String`, and `ShowAll`
//! for a list of them. The check asks each for another type. The output names both the type that
//! the header stands for and the one that is asked for. `ShowBeside` takes a `u8` beside the
//! `Value` of its own context, and the check asks for a `u16` there. Its header reads as the impl
//! writes it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E127

use cgp::prelude::*;

pub trait HasValue {
    type Value;
}

pub struct App;

impl HasValue for App {
    type Value = String;
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowOwn)]
impl Shower<<App as HasValue>::Value> {
    fn show(&self, value: &<App as HasValue>::Value) -> String {
        value.clone()
    }
}

#[cgp_impl(new ShowAll)]
impl Shower<Vec<<App as HasValue>::Value>> {
    fn show(&self, value: &Vec<<App as HasValue>::Value>) -> String {
        value.concat()
    }
}

#[cgp_impl(new ShowBeside)]
#[uses(HasValue)]
impl Shower<(u8, Self::Value)> {
    fn show(&self, _value: &(u8, Self::Value)) -> String {
        "a pair".to_owned()
    }
}

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.u8: ShowOwn,
        @ShowerComponent.String: ShowOwn,
        @ShowerComponent.Vec<u8>: ShowAll,
        @ShowerComponent.(u16, String): ShowBeside,
    }
}

check_components! {
    App {
        ShowerComponent: [
            u8,
            String,
            Vec<u8>,
            (u16, String),
        ],
    }
}

fn main() {}
