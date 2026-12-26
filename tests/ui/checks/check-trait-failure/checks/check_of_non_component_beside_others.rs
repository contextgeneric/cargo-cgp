//! Checks of a type that is no component's key, in the places where the tool leaves rustc's error.
//!
//! `App` lists `NotAKey` and `ShowerComponent` in one entry at three parameters, so each parameter
//! holds a check of both, and `ShowerComponent` fails at two of them for a reason of its own. The
//! check trait of `Shop` is the program's own, and the table of `Mall` checks the provider
//! `GreetHello`. rustc's errors on `NotAKey` stay, and those on `ShowerComponent` name its
//! provider.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E127

use cgp::prelude::*;
use cgp::core::component::CanUseComponent;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowByte)]
impl Shower<u8> {
    fn show(&self, _value: &u8) {}
}

pub struct NotAKey;

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowByte,
    }
}

check_components! {
    App {
        [NotAKey, ShowerComponent]: [u8, u16, u32],
    }
}

pub struct Shop;

pub trait CheckShop: CanUseComponent<NotAKey> {}

impl CheckShop for Shop {}

pub struct Mall;

check_components! {
    #[check_providers(GreetHello)]
    Mall {
        NotAKey,
    }
}

fn main() {}
