//! `#[cgp_impl]` headers that name the consumer trait of a component with a parameter, beside
//! checks that the right header does not serve either.
//!
//! `ShowNumber` has an impl for `u8` alone, and `ShowPair` one for a pair of a `Tag<u8>` and a
//! reference. The checks for `u16` and for a pair with a `Tag<u16>` fail with the right header too,
//! so each keeps a report. The one for `u32` has none, since `ShowAlias` is for an alias of it.
//! `ShowBoth` has two impls, and each check names the field that its own impl needs. The check of
//! `Shop` needs both impls of `ShowPlain`, and only their headers are wrong, so it has no report.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E103 CGP-E104 CGP-E110 CGP-E115

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

pub struct Tag<T>(pub T);

pub type Number = u32;

pub struct ShowNumber;

#[cgp_impl(ShowNumber)]
impl CanShow<u8> {
    fn show(&self, _value: &u8) {}
}

#[cgp_impl(new ShowPair)]
impl<'a, T> CanShow<(Tag<u8>, &'a T)> {
    fn show(&self, _value: &(Tag<u8>, &'a T)) {}
}

#[cgp_impl(new ShowAlias)]
impl CanShow<Number> {
    fn show(&self, _value: &u32) {}
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.[u8, u16]: ShowNumber,
        @ShowerComponent.[
            (Tag<u8>, &'static u8),
            (Tag<u16>, &'static u8),
        ]: ShowPair,
        @ShowerComponent.u32: ShowAlias,
    }
}

check_components! {
    App {
        ShowerComponent: [
            u8,
            u16,
            u32,
            (Tag<u8>, &'static u8),
            (Tag<u16>, &'static u8),
        ],
    }
}

pub struct ShowBoth;

#[cgp_impl(ShowBoth)]
#[uses(HasName)]
impl CanShow<u8> {
    fn show(&self, _value: &u8) {}
}

#[cgp_impl(ShowBoth)]
#[uses(HasAge)]
impl CanShow<u16> {
    fn show(&self, _value: &u16) {}
}

pub struct Robot;

delegate_components! {
    Robot {
        ShowerComponent: ShowBoth,
    }
}

check_components! {
    Robot {
        ShowerComponent: [u8, u16],
    }
}

pub struct ShowPlain;

#[cgp_impl(ShowPlain)]
impl CanShow<u8> {
    fn show(&self, _value: &u8) {}
}

#[cgp_impl(ShowPlain)]
impl CanShow<u16> {
    fn show(&self, _value: &u16) {}
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetBoth)]
#[uses(CanShow<u8>, CanShow<u16>)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Shop;

delegate_components! {
    Shop {
        ShowerComponent: ShowPlain,
        GreeterComponent: GreetBoth,
    }
}

check_components! {
    Shop {
        GreeterComponent,
    }
}

fn main() {}
