//! Providers whose header takes an associated type, wired where another type is asked for.
//!
//! `ShowOwn` implements `Shower` for `<App as HasValue>::Value`, which is `String`, and `ShowAll`
//! for a list of them. The check asks each for another type. The output must name both the type
//! that the header takes and the one that is asked for. `ShowPair` takes any `T` beside `T::Value`,
//! so no one argument of its header explains the failure.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E002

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

#[cgp_impl(new ShowPair)]
impl<T: HasValue> Shower<(T, T::Value)> {
    fn show(&self, _value: &(T, T::Value)) -> String {
        "a pair".to_owned()
    }
}

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.u8: ShowOwn,
        @ShowerComponent.String: ShowOwn,
        @ShowerComponent.Vec<u8>: ShowAll,
        @ShowerComponent.(App, u8): ShowPair,
        @ShowerComponent.(App, String): ShowPair,
    }
}

check_components! {
    App {
        ShowerComponent: [
            u8,
            String,
            Vec<u8>,
            (App, u8),
            (App, String),
        ],
    }
}

fn main() {}
