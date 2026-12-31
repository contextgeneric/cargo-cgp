#![feature(prelude_import)]
//! A field read from an argument whose type is a struct of another crate.
//!
//! `count_items` reads `len`, which is a private field of `Vec`. `greet_titled` reads `title` from
//! a struct of a library that derives `HasField` and has a field `name` alone. The program can
//! change neither struct, so a `help` to derive `HasField` or to add the field asks for an edit
//! that cannot be made. Each block says instead that the type is of another crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_crate_b::Person;
///The trait for the `count_items` operation.
pub trait CountItems<List> {
    ///The `count_items` operation.
    fn count_items(&self, list: &List) -> usize;
}
impl<__Context__, List> CountItems<List> for __Context__
where
    List: HasField<Symbol!("len"), Value = usize>,
{
    fn count_items(&self, list: &List) -> usize {
        let len: &usize = HasField::get_field(
            list,
            ::core::marker::PhantomData::<Symbol!("len")>,
        );
        let _ = list;
        *len
    }
}
///The trait for the `greet_titled` operation.
pub trait GreetTitled<Guest> {
    ///The `greet_titled` operation.
    fn greet_titled(&self, guest: &Guest) -> String;
}
impl<__Context__, Guest> GreetTitled<Guest> for __Context__
where
    Guest: HasField<Symbol!("title"), Value: ::core::convert::AsRef<str>>,
{
    fn greet_titled(&self, guest: &Guest) -> String {
        let title: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(guest, ::core::marker::PhantomData::<Symbol!("title")>),
        );
        let _ = guest;
        title.to_owned()
    }
}
pub struct App;
pub fn run(app: &App, list: &Vec<u8>, guest: &Person) {
    app.count_items(list);
    app.greet_titled(guest);
}
fn main() {}
