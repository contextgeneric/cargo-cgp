#![feature(prelude_import)]
//! Getter traits over a type that requires `Copy` of its parameter, which the traits do not
//! declare.
//!
//! rustc reports `T: Copy` at the attribute for the type in the signature, and its note names the
//! bound of `Limits`. That error is not on the copy of a getter's return, so it stays. The error on
//! the copy in `limit` stands at the attribute too, and names no getter.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Limits<T: Copy>(pub T);
#[automatically_derived]
impl<T: ::core::clone::Clone + Copy> ::core::clone::Clone for Limits<T> {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        Limits(::core::clone::Clone::clone(&self.0))
    }
}
#[automatically_derived]
impl<T: ::core::marker::Copy + Copy> ::core::marker::Copy for Limits<T> {}
pub trait HasOwnedLimits<T> {
    fn owned_limits(&self) -> Limits<T>;
}
impl<__Context__, T> HasOwnedLimits<T> for __Context__
where
    __Context__: HasField<Symbol!("owned_limits"), Value = Limits<T>>,
{
    fn owned_limits(&self) -> Limits<T> {
        copy_value(
            HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("owned_limits")>,
            ),
        )
    }
}
pub trait HasLimits<T> {
    fn limits(&self) -> &Limits<T>;
    fn limit(&self) -> T;
}
impl<__Context__, T> HasLimits<T> for __Context__
where
    __Context__: HasField<Symbol!("limits"), Value = Limits<T>>,
    __Context__: HasField<Symbol!("limit"), Value = T>,
{
    fn limits(&self) -> &Limits<T> {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("limits")>)
    }
    fn limit(&self) -> T {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("limit")>),
        )
    }
}
fn main() {}
