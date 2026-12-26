//! Two entries of a check table that overlap without being the same entry.
//!
//! The table of `App` lists `ShowerComponent: T` for every `T`, and then `ShowerComponent: u8`. The
//! one of `Shop` lists them the other way round. The one of `Mall` lists `&'a str` for every `'a`,
//! and then `&'static str`. Each entry is listed once, so the `[CGP-E015]` says that the check of
//! the later one overlaps another, whose place the label shows. Its `help` asks to remove either.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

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

pub struct App<T>(pub T);

delegate_components! {
    <T> App<T> {
        ShowerComponent: ShowNothing,
    }
}

// MISTAKE: `ShowerComponent: T` covers `ShowerComponent: u8` on `App<u8>`.
check_components! {
    <T> App<T> {
        ShowerComponent: T,
        ShowerComponent: u8,
    }
}

pub struct Shop<T>(pub T);

delegate_components! {
    <T> Shop<T> {
        ShowerComponent: ShowNothing,
    }
}

// MISTAKE: `ShowerComponent: T` covers `ShowerComponent: u8` on `Shop<u8>`.
check_components! {
    <T> Shop<T> {
        ShowerComponent: u8,
        ShowerComponent: T,
    }
}

pub struct Mall;

delegate_components! {
    Mall {
        ShowerComponent: ShowNothing,
    }
}

// MISTAKE: `ShowerComponent: &'a str` covers `ShowerComponent: &'static str`.
check_components! {
    <'a> Mall {
        ShowerComponent: &'a str,
        ShowerComponent: &'static str,
    }
}

fn main() {}
