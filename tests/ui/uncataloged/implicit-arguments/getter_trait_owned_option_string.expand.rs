#![feature(prelude_import)]
//! A getter trait whose owned return is `Option<String>`.
//!
//! `#[cgp_auto_getter]` copies an owned return through `copy_value`, which requires the trait's
//! declared return type to be `Copy`. `Option<String>` is not `Copy`, so rustc reports
//! `String: Copy` at the attribute, with notes that `Option<String>` needs it for `copy_value`.
//! The tool reads it as `[CGP-E071]` on the getter `nick` and its return type `Option<String>`.
//! Its help says to return `Option<&str>`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasNick {
    fn nick(&self) -> Option<String>;
}
impl<__Context__> HasNick for __Context__
where
    __Context__: HasField<Symbol!("nick"), Value = Option<String>>,
{
    fn nick(&self) -> Option<String> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("nick")>),
        )
    }
}
pub struct App {
    pub nick: Option<String>,
}
impl HasField<Symbol!("nick")> for App {
    type Value = Option<String>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("nick")>,
    ) -> &Self::Value {
        &self.nick
    }
}
impl HasFieldMut<Symbol!("nick")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("nick")>,
    ) -> &mut Self::Value {
        &mut self.nick
    }
}
fn main() {
    let app = App { nick: None };
    let _ = app.nick();
}
