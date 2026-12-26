//! A failing check of a component, where the program has a trait of its own over the component's
//! marker.
//!
//! `Audited` asks for `IsProviderFor<ShowerComponent, …>` as a supertrait, as the provider trait
//! `Shower` does. `ShowName` is written for another context and another value than `Robot` checks,
//! so the check keeps the text rewrite, which looks both traits of the component up by its marker.
//! It takes the trait whose blanket impl looks a provider up in a table, so the messages name
//! `Shower` and `CanShow`, and never `Audited`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002

use cgp::core::component::IsProviderFor;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

pub trait Audited<Context, T>: IsProviderFor<ShowerComponent, Context, T> {}

pub struct Person;

pub struct Robot;

pub struct ShowName;

#[cgp_provider]
impl Shower<Person, String> for ShowName {
    fn show(_context: &Person, _value: &String) {}
}

delegate_components! {
    Robot {
        ShowerComponent: ShowName,
    }
}

check_components! {
    Robot {
        ShowerComponent: u8,
    }
}

fn main() {}
