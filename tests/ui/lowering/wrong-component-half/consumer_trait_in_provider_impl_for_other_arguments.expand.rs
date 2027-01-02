#![feature(prelude_import)]
//! `#[cgp_impl]` headers that name the consumer trait of a component with a parameter, beside
//! checks that the right header does not serve either.
//!
//! `ShowNumber` has an impl for `u8` alone, and `ShowPair` one for a pair of a `Tag<u8>` and a
//! reference. The checks for `u16` and for a pair with a `Tag<u16>` fail with the right header too,
//! so each keeps a report. The one for `u32` has none, since `ShowAlias` is for an alias of it.
//! `ShowBoth` has two impls, and each check names the field that its own impl needs. The check of
//! `Shop` needs both impls of `ShowPlain`, and only their headers are wrong, so it has no report.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow<T> {
    fn show(&self, value: &T);
}
impl<__Context__, T> CanShow<T> for __Context__
where
    __Context__: Shower<__Context__, T>,
{
    fn show(&self, value: &T) {
        <__Context__ as Shower<__Context__, T>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
    fn show(__context__: &__Context__, value: &T);
}
impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, T> Shower<__Context__, T> for UseContext
where
    __Context__: CanShow<T>,
{
    fn show(__context__: &__Context__, value: &T) {
        <__Context__ as CanShow<T>>::show(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for UseContext
where
    __Context__: CanShow<T>,
{}
impl<__Context__, T, __Components__, __Path__> Shower<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: Shower<__Context__, T>,
{
    fn show(__context__: &__Context__, value: &T) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (T)>
        + Shower<__Context__, T>,
{}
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
pub trait HasAge {
    fn age(&self) -> &u8;
}
impl<__Context__> HasAge for __Context__
where
    __Context__: HasField<Symbol!("age"), Value = u8>,
{
    fn age(&self) -> &u8 {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("age")>)
    }
}
pub struct Tag<T>(pub T);
pub type Number = u32;
pub struct ShowNumber;
impl<__Context__> CanShow<__Context__, u8> for ShowNumber {
    fn show(__context__: &__Context__, _value: &u8) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (u8)> for ShowNumber {}
impl<'a, __Context__, T> CanShow<__Context__, (Tag<u8>, &'a T)> for ShowPair {
    fn show(__context__: &__Context__, _value: &(Tag<u8>, &'a T)) {}
}
impl<'a, __Context__, T> IsProviderFor<CanShowComponent, __Context__, ((Tag<u8>, &'a T))>
for ShowPair {}
///Provider `ShowPair` for [`CanShow`].
pub struct ShowPair;
impl<__Context__> CanShow<__Context__, Number> for ShowAlias {
    fn show(__context__: &__Context__, _value: &u32) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (Number)> for ShowAlias {}
///Provider `ShowAlias` for [`CanShow`].
pub struct ShowAlias;
pub struct App;
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ShowerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ShowerComponent),
    >: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>> for App {
    type Delegate = ShowNumber;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowNumber: IsProviderFor<
        PathCons<ShowerComponent, PathCons<u8, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<u16, __Wildcard__>>> for App {
    type Delegate = ShowNumber;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<u16, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowNumber: IsProviderFor<
        PathCons<ShowerComponent, PathCons<u16, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<ShowerComponent, PathCons<(Tag<u8>, &'static u8), __Wildcard__>>,
> for App {
    type Delegate = ShowPair;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<(Tag<u8>, &'static u8), __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowPair: IsProviderFor<
        PathCons<ShowerComponent, PathCons<(Tag<u8>, &'static u8), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<ShowerComponent, PathCons<(Tag<u16>, &'static u8), __Wildcard__>>,
> for App {
    type Delegate = ShowPair;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<(Tag<u16>, &'static u8), __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowPair: IsProviderFor<
        PathCons<ShowerComponent, PathCons<(Tag<u16>, &'static u8), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ShowerComponent, PathCons<u32, __Wildcard__>>> for App {
    type Delegate = ShowAlias;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ShowerComponent, PathCons<u32, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    ShowAlias: IsProviderFor<
        PathCons<ShowerComponent, PathCons<u32, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ShowerComponent, u8> for App {}
impl __CheckApp<ShowerComponent, u16> for App {}
impl __CheckApp<ShowerComponent, u32> for App {}
impl __CheckApp<ShowerComponent, (Tag<u8>, &'static u8)> for App {}
impl __CheckApp<ShowerComponent, (Tag<u16>, &'static u8)> for App {}
pub struct ShowBoth;
impl<__Context__> CanShow<__Context__, u8> for ShowBoth
where
    __Context__: HasName,
{
    fn show(__context__: &__Context__, _value: &u8) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (u8)> for ShowBoth
where
    __Context__: HasName,
{}
impl<__Context__> CanShow<__Context__, u16> for ShowBoth
where
    __Context__: HasAge,
{
    fn show(__context__: &__Context__, _value: &u16) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (u16)> for ShowBoth
where
    __Context__: HasAge,
{}
pub struct Robot;
impl DelegateComponent<ShowerComponent> for Robot {
    type Delegate = ShowBoth;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Robot
where
    ShowBoth: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckRobot<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRobot<ShowerComponent, u8> for Robot {}
impl __CheckRobot<ShowerComponent, u16> for Robot {}
pub struct ShowPlain;
impl<__Context__> CanShow<__Context__, u8> for ShowPlain {
    fn show(__context__: &__Context__, _value: &u8) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (u8)> for ShowPlain {}
impl<__Context__> CanShow<__Context__, u16> for ShowPlain {
    fn show(__context__: &__Context__, _value: &u16) {}
}
impl<__Context__> IsProviderFor<CanShowComponent, __Context__, (u16)> for ShowPlain {}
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
impl<__Context__> Greeter<__Context__> for GreetBoth
where
    __Context__: CanShow<u8> + CanShow<u16>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetBoth
where
    __Context__: CanShow<u8> + CanShow<u16>,
{}
///Provider `GreetBoth` for [`Greeter`].
pub struct GreetBoth;
pub struct Shop;
impl DelegateComponent<ShowerComponent> for Shop {
    type Delegate = ShowPlain;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Shop
where
    ShowPlain: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for Shop {
    type Delegate = GreetBoth;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop
where
    GreetBoth: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<GreeterComponent, ()> for Shop {}
fn main() {}
