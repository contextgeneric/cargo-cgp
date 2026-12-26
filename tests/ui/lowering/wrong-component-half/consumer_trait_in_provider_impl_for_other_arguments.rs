//! `#[cgp_impl]` headers that name the consumer trait of a component with a parameter, beside
//! checks that the right header does not serve either.
//!
//! `ShowNumber` has an impl for `u8` alone, and `ShowPair` one for a pair of a `Tag<u8>` and a
//! reference. The checks for `u16` and for a pair with a `Tag<u16>` fail for their arguments too.
//! They are dropped with those that the headers explain. `ShowBoth` has two impls, whose missing
//! fields `name` and `age` are not named.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: hidden
//@codes: CGP-E032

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

fn main() {}
