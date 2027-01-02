#![feature(prelude_import)]
//! Provider headers whose derived component name is another struct of the program, for providers
//! that need something which the context lacks too.
//!
//! Each header is `[CGP-E070]`. The missing field of `GreetWith<u8>`, also inside `GreetTwice`, and
//! the bound that `String` lacks for `ShowAny` are mistakes of their own, and each keeps its
//! report. The check of `ShowAny` for `u8` fails for the header alone, so it gets none.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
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
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreetKey`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreetKey, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreetKey> + IsProviderFor<GreetKey, __Context__, ()>,
    <__Provider__ as DelegateComponent<GreetKey>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreetKey,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreetKey;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreetKey, __Context__, ()> for UseContext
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
impl<__Context__, __Components__, __Path__> IsProviderFor<GreetKey, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreetKey, __Context__, ()> + Greeter<__Context__>,
{}
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: Shower<__Context__, Value>,
{
    fn show(&self, value: Value) {
        <__Context__ as Shower<__Context__, Value>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowKey`], beside it.
pub trait Shower<__Context__, Value>: IsProviderFor<ShowKey, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: Value);
}
impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowKey>
        + IsProviderFor<ShowKey, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<ShowKey>>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: Value) {
        <<__Provider__ as DelegateComponent<
            ShowKey,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowKey;
impl<__Context__, Value> Shower<__Context__, Value> for UseContext
where
    __Context__: CanShow<Value>,
{
    fn show(__context__: &__Context__, value: Value) {
        <__Context__ as CanShow<Value>>::show(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowKey, __Context__, (Value)> for UseContext
where
    __Context__: CanShow<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Shower<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: Value) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<ShowKey, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<ShowKey, __Context__, (Value)>
        + Shower<__Context__, Value>,
{}
pub struct GreeterComponent;
pub struct ShowerComponent;
impl<__Context__, T> Greeter<__Context__> for GreetWith<T>
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn greet(__context__: &__Context__) {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        {
            ::std::io::_print(format_args!("{0}\n", name));
        };
    }
}
impl<__Context__, T> IsProviderFor<GreeterComponent, __Context__, ()> for GreetWith<T>
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetWith` for [`Greeter`].
pub struct GreetWith<T>(pub ::core::marker::PhantomData<T>);
impl<__Context__, Inner> Greeter<__Context__> for GreetTwice<Inner>
where
    Inner: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        Inner::greet(__context__);
        Inner::greet(__context__);
    }
}
impl<__Context__, Inner> IsProviderFor<GreetKey, __Context__, ()> for GreetTwice<Inner>
where
    Inner: IsProviderFor<GreetKey, __Context__, ()> + Greeter<__Context__>,
{}
///Provider `GreetTwice` for [`Greeter`].
pub struct GreetTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
impl<__Context__, Value: Copy> Shower<__Context__, Value> for ShowAny {
    fn show(__context__: &__Context__, _value: Value) {}
}
impl<__Context__, Value: Copy> IsProviderFor<ShowerComponent, __Context__, (Value)>
for ShowAny {}
///Provider `ShowAny` for [`Shower`].
pub struct ShowAny;
pub struct App;
impl DelegateComponent<GreetKey> for App {
    type Delegate = GreetWith<u8>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<GreetKey, __Context__, __Params__>
for App
where
    GreetWith<u8>: IsProviderFor<GreetKey, __Context__, __Params__>,
{}
impl DelegateComponent<ShowKey> for App {
    type Delegate = ShowAny;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<ShowKey, __Context__, __Params__>
for App
where
    ShowAny: IsProviderFor<ShowKey, __Context__, __Params__>,
{}
pub struct Shop;
impl DelegateComponent<GreetKey> for Shop {
    type Delegate = GreetTwice<GreetWith<u8>>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<GreetKey, __Context__, __Params__>
for Shop
where
    GreetTwice<GreetWith<u8>>: IsProviderFor<GreetKey, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreetKey, ()> for App {}
impl __CheckApp<ShowKey, u8> for App {}
impl __CheckApp<ShowKey, String> for App {}
trait __CheckShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckShop<GreetKey, ()> for Shop {}
fn main() {}
