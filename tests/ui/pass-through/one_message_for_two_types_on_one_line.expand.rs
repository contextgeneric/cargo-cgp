#![feature(prelude_import)]
//! A trait of the program whose own message names no type, unmet by two types on one line.
//!
//! `#[diagnostic::on_unimplemented]` replaces rustc's headline, so two errors about different
//! types have the same one. What tells them apart is the label in the first function, and only a
//! note in the others. In `carets_overlap`, one call is the argument of the other. In
//! `carets_in_one_macro`, the two calls of a macro stand on two lines, and rustc puts both carets
//! at one place in the macro's body. In `one_caret`, a single argument fails two bounds of the
//! function, on its own type and on an associated type of it. Each function has two mistakes, so
//! each must show two errors.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
#[diagnostic::on_unimplemented(
    message = "this type cannot be stored",
    label = "`{Self}` is not storable"
)]
pub trait Storable {}
fn store<T: Storable>(_value: T) {}
#[diagnostic::on_unimplemented(
    message = "this type cannot be sent",
    label = "not sendable"
)]
pub trait Sendable {}
fn transmit<T: Sendable>(_value: T) -> bool {
    true
}
#[rustfmt::skip]
fn label_names_the_type() {
    store(1u8);
    store("a");
}
#[rustfmt::skip]
fn only_a_note_names_the_type() {
    transmit(1u8);
    transmit("a");
}
fn carets_overlap() {
    transmit(transmit("a"));
}
macro_rules! transmit_one {
    ($value:expr) => {
        transmit([$value])
    };
}
fn carets_in_one_macro() {
    transmit([1u8]);
    transmit(["a"]);
}
pub struct Crate;
pub struct Parcel;
pub trait Holds {
    type Item;
}
impl Holds for Crate {
    type Item = Parcel;
}
fn transmit_all<T>(_value: T)
where
    T: Holds + Sendable,
    T::Item: Sendable,
{}
fn one_caret() {
    transmit_all(Crate);
}
fn main() {
    carets_in_one_macro();
    label_names_the_type();
    only_a_note_names_the_type();
    carets_overlap();
    one_caret();
}
