//! A provider with a general impl and one for a local type, which only a bound keeps apart.
//!
//! The general impl takes every `Copy` type, and `Local` is not one, so rustc accepts both impls.
//! The one for `Local` is meant, and it reads the field `name`, which the contexts lack. The two
//! providers differ in the order of their impls alone, and both blocks should name the field. The
//! bound `Local: Copy` is no cause: with it, the two impls would overlap.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110 CGP-E117

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

pub struct Local;

pub struct ShowGeneralFirst;

#[cgp_impl(ShowGeneralFirst)]
impl<Value: Copy> Shower<Value> {
    fn show(&self, _value: &Value) -> String {
        "copied".to_owned()
    }
}

#[cgp_impl(ShowGeneralFirst)]
impl Shower<Local> {
    fn show(&self, _value: &Local, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

pub struct ShowLocalFirst;

#[cgp_impl(ShowLocalFirst)]
impl Shower<Local> {
    fn show(&self, _value: &Local, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[cgp_impl(ShowLocalFirst)]
impl<Value: Copy> Shower<Value> {
    fn show(&self, _value: &Value) -> String {
        "copied".to_owned()
    }
}

#[derive(HasField)]
pub struct AppOne {
    pub port: u16,
}

#[derive(HasField)]
pub struct AppTwo {
    pub port: u16,
}

delegate_components! {
    AppOne {
        ShowerComponent: ShowGeneralFirst,
    }
}

delegate_components! {
    AppTwo {
        ShowerComponent: ShowLocalFirst,
    }
}

check_components! {
    AppOne {
        ShowerComponent: Local,
    }
}

check_components! {
    AppTwo {
        ShowerComponent: Local,
    }
}

fn main() {}
