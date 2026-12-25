//! A getter trait whose owned returns are types of the program, an `Option` of one, an array, and a
//! `Cow`.
//!
//! None of them is `Copy`. The tool lists the getters in the trait's order in one `[CGP-E071]`. Its
//! help returns each type behind a `&`, since only `String` and `Option<String>` have a shorter
//! borrowed form.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

use std::borrow::Cow;

use cgp::prelude::*;

pub mod config {
    pub struct Config {
        pub size: u32,
    }
}

pub struct Limits<T>(pub T);

#[cgp_auto_getter]
pub trait HasSettings {
    fn config(&self) -> config::Config;

    fn fallback(&self) -> Option<config::Config>;

    fn limits(&self) -> Limits<u32>;

    fn names(&self) -> [String; 2];

    fn motto(&self) -> Cow<'static, str>;
}

fn main() {}
