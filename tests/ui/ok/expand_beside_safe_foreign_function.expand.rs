#![feature(prelude_import)]
//! A foreign function that is declared `safe`, beside CGP code that has nothing to do with it.
//!
//! The parser of `cargo cgp expand` keeps `safe fn` as bare tokens, which its printer does not
//! know. Only the block of the declaration may stay as the compiler prints it, and the fields of
//! `App` read in CGP's own notation.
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
unsafe extern "C" {
    pub safe fn abs(value: i32)
    -> i32;
}
fn main() {}
