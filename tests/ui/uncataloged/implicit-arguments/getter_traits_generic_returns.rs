//! Getter traits whose owned returns are an abstract type, a type parameter, the trait's own type,
//! and a type with the trait's lifetime.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires `Copy`. The
//! tool leaves out a return type that depends on a parameter, since whether it is `Copy` depends on
//! what the program chooses. So rustc's four errors stay, at the attributes, and name no getter.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

#[cgp_auto_getter]
#[use_type(HasNameType.Name)]
pub trait HasName {
    fn name(&self) -> Name;
}

#[cgp_auto_getter]
pub trait HasItem<Item> {
    fn item(&self) -> Item;
}

#[cgp_auto_getter]
pub trait HasTitle {
    type Title;

    fn title(&self) -> Self::Title;
}

#[cgp_auto_getter]
pub trait HasText<'a> {
    fn text(&self) -> Cow<'a, str>;
}

use std::borrow::Cow;

fn main() {}
