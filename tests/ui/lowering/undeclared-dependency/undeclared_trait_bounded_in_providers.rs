//! Providers that call an undeclared trait on the context, while another parameter has a bound by
//! it.
//!
//! `GreetBoth` calls it as a method and `GreetByPath` by a path. `total` declares `CanPrice` for
//! its `Shop` alone, with another argument than the one that the context needs. A bound on any type
//! counts as the declaration, so rustc's `E0599`s stay.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u32;
}

#[cgp_component(Host)]
pub trait CanHost<Guest> {
    fn host(&self, guest: &Guest) -> u32;
}

#[cgp_impl(new GreetBoth)]
impl<Guest> Host<Guest>
where
    Guest: CanGreet,
{
    fn host(&self, guest: &Guest) -> u32 {
        guest.greet() + self.greet()
    }
}

#[cgp_impl(new GreetByPath)]
impl<Guest> Host<Guest>
where
    Guest: CanGreet,
{
    fn host(&self, guest: &Guest) -> u32 {
        guest.greet() + Self::greet(self)
    }
}

#[cgp_component(Pricer)]
pub trait CanPrice<Item> {
    fn price(&self, item: Item) -> u32;
}

#[cgp_fn]
pub fn total<Shop>(&self, shop: &Shop) -> u32
where
    Shop: CanPrice<u16>,
{
    shop.price(2u16) + self.price(1u8)
}

fn main() {}
