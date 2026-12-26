#![feature(prelude_import)]
//! An undeclared provider on contexts with parameters of several kinds, called with several
//! arguments.
//!
//! The parameters are a type, a lifetime with two types, one of them written twice, and a constant.
//! Each entry leaves its context unable to use the component, whatever the arguments are, so each
//! call overflows (`E0275`). Each overflow only follows from the `[CGP-E043]` on the entry. The
//! tool drops it only where the context reads as the entry writes it, so these stay.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
        __Context__::greet(self)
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
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        __Context__::greet(__context__)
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
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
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
pub struct App<T>(pub T);
impl<T> DelegateComponent<GreeterComponent> for App<T> {
    type Delegate = GreetHi;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App<T>
where
    GreetHi: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn greet_nested() {
    App(
            ::alloc::boxed::box_assume_init_into_vec_unsafe(
                ::alloc::intrinsics::write_box_via_move(
                    ::alloc::boxed::Box::new_uninit(),
                    [(1_u8, "a")],
                ),
            ),
        )
        .greet();
}
pub fn greet_closure(function: Box<dyn Fn(u8) -> Option<u8>>) {
    App(function).greet();
}
pub fn greet_symbol() {
    App(PhantomData::<Symbol!("a>, b")>).greet();
}
pub fn greet_in_generic<U>(app: App<U>) {
    app.greet();
}
pub struct View<'a, T, U>(pub &'a T, pub U);
impl<'a, T, U> DelegateComponent<GreeterComponent> for View<'a, Vec<T>, (U, T)> {
    type Delegate = GreetHi;
}
impl<
    'a,
    T,
    U,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for View<'a, Vec<T>, (U, T)>
where
    GreetHi: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn greet_view(view: View<'_, Vec<u8>, (u16, u8)>) {
    view.greet();
}
pub struct Grid<const SIZE: usize>;
impl<const SIZE: usize> DelegateComponent<GreeterComponent> for Grid<SIZE> {
    type Delegate = GreetHi;
}
impl<
    const SIZE: usize,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Grid<SIZE>
where
    GreetHi: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
pub fn greet_grid(grid: Grid<3>) {
    grid.greet();
}
fn main() {}
