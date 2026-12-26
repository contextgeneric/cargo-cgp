//! Tables with `#[check_providers]` whose checks conflict in other ways than one repeated entry.
//!
//! The tool leaves each of rustc's `E0119`s. They name the generated check trait, and their carets
//! are on the table and its attribute. An entry that is listed twice gives one for each provider,
//! and a provider that is named twice gives one for each entry.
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

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}

pub struct ShowOne;

#[cgp_impl(ShowOne)]
impl Greeter {
    fn greet(&self) -> String {
        "one".to_owned()
    }
}

#[cgp_impl(ShowOne)]
impl<T> Shower<T> {
    fn show(&self, _value: T) -> String {
        "one".to_owned()
    }
}

pub struct ShowTwo;

#[cgp_impl(ShowTwo)]
impl Greeter {
    fn greet(&self) -> String {
        "two".to_owned()
    }
}

#[cgp_impl(ShowTwo)]
impl<T> Shower<T> {
    fn show(&self, _value: T) -> String {
        "two".to_owned()
    }
}

pub struct App;

// MISTAKE: the table lists `ShowerComponent: u8` twice, beside an entry that it lists once.
check_components! {
    #[check_providers(ShowOne, ShowTwo)]
    App {
        GreeterComponent,
        ShowerComponent: u8,
        ShowerComponent: u8,
    }
}

pub struct Mall;

// MISTAKE: the attribute names `ShowOne` twice.
check_components! {
    #[check_providers(ShowOne, ShowOne)]
    Mall {
        GreeterComponent,
        ShowerComponent: u8,
    }
}

pub struct Kiosk<T>(pub T);

// MISTAKE: the two entries on `Vec` overlap for `Kiosk<u8>`.
check_components! {
    #[check_providers(ShowOne)]
    <T> Kiosk<T> {
        GreeterComponent,
        ShowerComponent: Vec<T>,
        ShowerComponent: u16,
        ShowerComponent: Vec<u8>,
    }
}

pub struct Shop;

check_components! {
    #[check_providers(ShowOne)]
    Shop {
        GreeterComponent,
    }
}

// MISTAKE: the table writes this impl itself.
impl __CheckShop<GreeterComponent, Shop, ()> for ShowOne {}

fn main() {}
