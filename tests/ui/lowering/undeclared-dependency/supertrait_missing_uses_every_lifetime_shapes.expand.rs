#![feature(prelude_import)]
//! Requirements over every lifetime, each beside a `HasName` that the provider lacks too.
//!
//! The lifetimes stand among the arguments of the trait and in a reference, and one requirement has
//! two of them. The `[CGP-E036]` writes each with its `for<…>`, so the help compiles. `CanBow`
//! writes one requirement in its `where` clause and in `#[extend]`, and the report lists it once.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub trait TagFor<T: ?Sized> {}
pub trait CanPair<'a, 'b, T> {}
pub trait CanGreet: HasName + for<'x, 'y> CanPair<
        'x,
        'y,
        &'x u8,
    > + for<'b> TagFor<&'b str> {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
{
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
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
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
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
    __Context__: HasName + for<'x, 'y> CanPair<'x, 'y, &'x u8> + for<'b> TagFor<&'b str>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetHello {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
pub trait CanBow: HasName + for<'b> TagFor<&'b str>
where
    Self: for<'b> TagFor<&'b str>,
{
    fn bow(&self);
}
impl<__Context__> CanBow for __Context__
where
    Self: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
    __Context__: Bower<__Context__>,
{
    fn bow(&self) {
        <__Context__ as Bower<__Context__>>::bow(self)
    }
}
///Provider trait for [`CanBow`]. A provider imports this trait's component key, [`BowerComponent`], beside it.
pub trait Bower<__Context__>: IsProviderFor<BowerComponent, __Context__, ()>
where
    __Context__: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
{
    fn bow(__context__: &__Context__);
}
impl<__Provider__, __Context__> Bower<__Context__> for __Provider__
where
    __Context__: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
    __Provider__: DelegateComponent<BowerComponent>
        + IsProviderFor<BowerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<BowerComponent>>::Delegate: Bower<__Context__>,
{
    fn bow(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            BowerComponent,
        >>::Delegate as Bower<__Context__>>::bow(__context__)
    }
}
///Component marker for [`CanBow`].
pub struct BowerComponent;
impl<__Context__> Bower<__Context__> for UseContext
where
    __Context__: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
    __Context__: CanBow,
{
    fn bow(__context__: &__Context__) {
        <__Context__ as CanBow>::bow(__context__)
    }
}
impl<__Context__> IsProviderFor<BowerComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
    __Context__: CanBow,
{}
impl<__Context__, __Components__, __Path__> Bower<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Bower<__Context__>,
{
    fn bow(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Bower<__Context__>>::bow(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BowerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<&'b str>,
    __Context__: HasName + for<'b> TagFor<&'b str>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BowerComponent, __Context__, ()> + Bower<__Context__>,
{}
impl<__Context__> Bower<__Context__> for BowHello {
    fn bow(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<BowerComponent, __Context__, ()> for BowHello {}
///Provider `BowHello` for [`Bower`].
pub struct BowHello;
fn main() {}
