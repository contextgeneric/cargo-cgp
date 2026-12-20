#![feature(prelude_import)]
//! A getter trait with three owned returns, two of which are not `Copy`.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires the return
//! type to be `Copy`. `age` returns a `u64`, which is `Copy`, while `name` returns a `String` and
//! `nick` an `Option<String>`. rustc reports one `String: Copy` at the attribute for the two, with
//! a note that names `Option<String>`. The tool reads it as `[CGP-E071]` on the getters `name` and
//! `nick`, with a help for each, and leaves `age` out.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasProfile {
    fn name(&self) -> String;
    fn age(&self) -> u64;
    fn nick(&self) -> Option<String>;
}
impl<__Context__> HasProfile for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
    __Context__: HasField<Symbol!("age"), Value = u64>,
    __Context__: HasField<Symbol!("nick"), Value = Option<String>>,
{
    fn name(&self) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
    fn age(&self) -> u64 {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("age")>),
        )
    }
    fn nick(&self) -> Option<String> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("nick")>),
        )
    }
}
pub struct App {
    pub name: String,
    pub age: u64,
    pub nick: Option<String>,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl HasField<Symbol!("age")> for App {
    type Value = u64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &Self::Value {
        &self.age
    }
}
impl HasFieldMut<Symbol!("age")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("age")>,
    ) -> &mut Self::Value {
        &mut self.age
    }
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
    let app = App {
        name: "a".to_owned(),
        age: 1,
        nick: None,
    };
    let _ = (app.name(), app.age(), app.nick());
}
