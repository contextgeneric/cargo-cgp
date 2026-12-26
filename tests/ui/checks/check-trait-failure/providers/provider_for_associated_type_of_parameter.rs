//! Providers whose header takes an associated type of the impl's own parameter.
//!
//! `ShowOwn` takes the `Value` of its context, and `ShowPair` any `T` beside `T::Value`. The check
//! asks each for another type. The tool compares a header before such a type is settled, so it
//! takes both impls for a match and names no cause. The compiler's note names both types for
//! `ShowOwn` alone.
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
#[uses(HasValue)]
impl Shower<Self::Value> {
    fn show(&self, _value: &Self::Value) -> String {
        "a value".to_owned()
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

        @ShowerComponent.[u8, String]: ShowOwn,
        @ShowerComponent.[(App, u8), (App, String)]: ShowPair,
    }
}

check_components! {
    App {
        ShowerComponent: [
            u8,
            String,
            (App, u8),
            (App, String),
        ],
    }
}

fn main() {}
