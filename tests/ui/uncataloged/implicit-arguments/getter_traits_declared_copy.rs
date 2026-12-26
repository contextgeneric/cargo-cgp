//! Getter traits that declare `Copy` for their generic returns, each beside an owned `String`.
//!
//! The bound stands on a parameter, on the trait's own type, in a `where` clause on an abstract
//! type, and on an abstract type itself. So each `[CGP-E071]` names the `String` getter alone.
//! `HasTitle` can hold one getter alone, and has no error.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

#[cgp_type]
pub trait HasKeyType {
    type Key: Copy;
}

#[cgp_auto_getter]
pub trait HasItem<Item: Copy> {
    fn item(&self) -> Item;

    fn item_label(&self) -> String;
}

#[cgp_auto_getter]
pub trait HasTitle {
    type Title: Copy;

    fn title(&self) -> Self::Title;
}

#[cgp_auto_getter]
#[use_type(HasNameType.Name)]
pub trait HasName
where
    Name: Copy,
{
    fn name(&self) -> Option<Name>;

    fn name_label(&self) -> String;
}

#[cgp_getter]
#[use_type(HasKeyType.Key)]
pub trait HasKey {
    fn key(&self) -> (Key, u8);

    fn key_label(&self) -> String;
}

fn main() {}
