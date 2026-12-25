//! An entry listed twice whose context or parameters hold a lifetime, a path, or a list of types.
//!
//! The `[CGP-E015]` prints each type as the compiler does, with its lifetimes, and with a list as
//! its macro: `&'static str`, `Borrowed<'a>`, `Life<'a>`, and `Product![u8, u16]`. A type that the
//! program writes by a path reads by its name.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

use cgp::core::field::types::Life;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}

#[cgp_impl(new ShowNothing)]
impl<T> Shower<T> {
    fn show(&self, _value: T) -> String {
        String::new()
    }
}

#[cgp_component(Reader)]
pub trait CanRead<'a, T> {
    fn read(&self, value: &'a T) -> String;
}

#[cgp_impl(new ReadNothing)]
impl<'a, T> Reader<'a, T> {
    fn read(&self, _value: &'a T) -> String {
        String::new()
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowNothing,
    }
}

// MISTAKE: the table lists `ShowerComponent: &'static str` twice.
check_components! {
    App {
        ShowerComponent: &'static str,
        ShowerComponent: &'static str,
    }
}

pub struct Shop;

delegate_components! {
    Shop {
        ShowerComponent: ShowNothing,
    }
}

// MISTAKE: the table lists the entry with the map and the list twice.
check_components! {
    Shop {
        ShowerComponent: (std::collections::BTreeMap<u8, u8>, Product![u8, u16]),
        ShowerComponent: (std::collections::BTreeMap<u8, u8>, Product![u8, u16]),
    }
}

pub struct Borrowed<'a>(pub &'a str);

delegate_components! {
    <'a> Borrowed<'a> {
        ReaderComponent: ReadNothing,
    }
}

// MISTAKE: the table lists `ReaderComponent: (Life<'a>, u8)` twice.
check_components! {
    <'a> Borrowed<'a> {
        ReaderComponent: (Life<'a>, u8),
        ReaderComponent: (Life<'a>, u8),
    }
}

fn main() {}
