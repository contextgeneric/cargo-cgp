#![feature(prelude_import)]
//! A getter trait whose owned returns are types of the program, an `Option` of one, an array, and a
//! `Cow`.
//!
//! None of them is `Copy`. The tool lists the getters in the trait's order in one `[CGP-E071]`. Its
//! help returns each type behind a `&`, since only `String` and `Option<String>` have a shorter
//! borrowed form.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::borrow::Cow;
use cgp::prelude::*;
pub mod config {
    pub struct Config {
        pub size: u32,
    }
}
pub struct Limits<T>(pub T);
pub trait HasSettings {
    fn config(&self) -> config::Config;
    fn fallback(&self) -> Option<config::Config>;
    fn limits(&self) -> Limits<u32>;
    fn names(&self) -> [String; 2];
    fn motto(&self) -> Cow<'static, str>;
}
impl<__Context__> HasSettings for __Context__
where
    __Context__: HasField<Symbol!("config"), Value = config::Config>,
    __Context__: HasField<Symbol!("fallback"), Value = Option<config::Config>>,
    __Context__: HasField<Symbol!("limits"), Value = Limits<u32>>,
    __Context__: HasField<Symbol!("names"), Value = [String; 2]>,
    __Context__: HasField<Symbol!("motto"), Value = Cow<'static, str>>,
{
    fn config(&self) -> config::Config {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("config")>),
        )
    }
    fn fallback(&self) -> Option<config::Config> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("fallback")>),
        )
    }
    fn limits(&self) -> Limits<u32> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("limits")>),
        )
    }
    fn names(&self) -> [String; 2] {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("names")>),
        )
    }
    fn motto(&self) -> Cow<'static, str> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("motto")>),
        )
    }
}
fn main() {}
