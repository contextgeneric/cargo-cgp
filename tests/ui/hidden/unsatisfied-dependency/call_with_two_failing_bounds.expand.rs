#![feature(prelude_import)]
//! Two bounds of one call that fail for a context, of which one is on a trait of CGP.
//!
//! `App` lacks the field `name` that `GetName` reads, and does not implement `Clone`. The function
//! `keep` and the struct `Holder` require both. rustc reports each bound at the same argument, and
//! names the bound in a note. The output must have the error on `Clone` beside the one on the
//! missing field, whose repeat at the second call can go.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
pub fn keep<T: GetName + Clone>(_value: T) {}
pub struct Holder<T: GetName + Clone>(pub T);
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
pub fn build() -> App {
    App { label: String::new() }
}
fn main() {
    keep(build());
    let _holder = Holder(build());
}
