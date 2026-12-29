#![feature(prelude_import)]
//! A constant from `offset_of!`, beside CGP code that has nothing to do with it.
//!
//! `offset_of!` expands to `k#offset_of(…)`, which the parser of `cargo cgp expand` does not know.
//! Only the value of the constant may stay as the compiler prints it, and the fields of `App` read
//! in CGP's own notation.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct App {
    pub name: String,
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
pub const NAME_OFFSET: usize = const {
    k#offset_of(App, name)
};
fn main() {}
