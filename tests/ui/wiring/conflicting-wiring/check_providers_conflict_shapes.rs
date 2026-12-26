//! Tables with `#[check_providers]` whose checks conflict in other ways than one repeated entry.
//!
//! Each mistake has one `[CGP-E015]`. An entry that is listed twice conflicts once for each
//! provider, and a provider that is named twice once for each entry. The second kind is told by its
//! two places in the attribute, and its help asks to name the provider once. The overlap in `Kiosk`
//! names its own entry and not the first of the table. Those in `Booth` and `Stand` name the
//! component alone, since rustc's message has the parameters `(u8, u8)`, and for `Stand` the key
//! too, which no entry writes.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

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

#[cgp_component {
    name: KeyedComponent<I>,
    provider: Keyed,
}]
pub trait CanKey<I> {
    fn key(&self, value: I);
}

#[cgp_impl(ShowOne: KeyedComponent<I>)]
impl<I> Keyed<I> {
    fn key(&self, _value: I) {}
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

pub struct Booth<T, U>(pub T, pub U);

// MISTAKE: the two entries on pairs overlap for `Booth<u8, u8>`.
check_components! {
    #[check_providers(ShowOne)]
    <T, U> Booth<T, U> {
        ShowerComponent: u16,
        ShowerComponent: (T, u8),
        ShowerComponent: (u8, U),
    }
}

pub struct Stand<T, U>(pub T, pub U);

// MISTAKE: the two keyed entries overlap for `Stand<u8, u8>`.
check_components! {
    #[check_providers(ShowOne)]
    <T, U> Stand<T, U> {
        GreeterComponent,
        KeyedComponent<(T, u8)>: (T, u8),
        KeyedComponent<(u8, U)>: (u8, U),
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
