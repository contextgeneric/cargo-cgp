#![feature(prelude_import)]
//! A value of a tuple struct whose bound fails, given where it needs a trait that it does not
//! implement.
//!
//! `App` lacks the field `name` that the bound of `Holder` reads. The `Holder` that is built has no
//! `Clone`, which is a mistake of its own that rustc reports on the whole constructor call. The
//! output should have both errors. The tool reads the second one as the failure of `Holder`'s
//! bound, and drops it as a repeat.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `get_name` operation.
trait GetName {
    ///The `get_name` operation.
    fn get_name(&self) -> String;
}
impl<__Context__> GetName for __Context__
where
    Self: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    fn get_name(&self) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        );
        name.to_owned()
    }
}
pub struct Holder<T: GetName>(pub T);
pub fn keep<T: Clone>(_value: T) {}
pub struct App {
    pub label: String,
}
impl HasField<Symbol!("label")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &Self::Value {
        &self.label
    }
}
impl HasFieldMut<Symbol!("label")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("label")>,
    ) -> &mut Self::Value {
        &mut self.label
    }
}
fn main() {
    let app = App { label: String::new() };
    keep(Holder(app));
}
