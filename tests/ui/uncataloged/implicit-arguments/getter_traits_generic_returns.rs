//! Getter traits whose owned returns are an abstract type, a type parameter, the trait's own type,
//! and a type with the trait's lifetime.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires `Copy`. The
//! `[CGP-E071]` says that the first three may not be `Copy`, and its help offers a reference or the
//! bound to declare. A `Cow` is never `Copy`, so its help offers a reference alone.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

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
