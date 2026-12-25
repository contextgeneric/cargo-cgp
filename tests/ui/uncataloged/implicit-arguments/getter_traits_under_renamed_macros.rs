//! Owned getters under a renamed `#[cgp_auto_getter]`, and several in one `#[cgp_getter]`
//! component.
//!
//! The tool finds a getter by its `copy_value` call and not by the macro's name, so the renamed
//! macro gets its `[CGP-E071]`. The component's error lists `first` and `last`, and leaves out
//! `age`, which is `Copy`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::{cgp_auto_getter as fields, *};

#[fields]
pub trait HasName {
    fn name(&self) -> String;
}

#[cgp_getter]
pub trait HasNames {
    fn first(&self) -> String;

    fn age(&self) -> u8;

    fn last(&self) -> Option<String>;
}

fn main() {}
