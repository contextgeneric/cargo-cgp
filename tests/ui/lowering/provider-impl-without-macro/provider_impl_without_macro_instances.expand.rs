#![feature(prelude_import)]
//! Providers whose impls lack `#[cgp_provider]`, checked as other instances than their impls name.
//!
//! Each impl is `[CGP-E039]`. The checks fail for that alone, so the tool drops them: a provider
//! that rustc writes with its module, one with a lifetime, a type, and a constant, one that leaves
//! its default argument out, one inside another provider, and one for a component with parameters.
//! rustc's error on each impl says which `IsProviderFor` impl is missing, over the impl's
//! parameters, and each check fails on an instance of it.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseContext;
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
pub trait CanShow<Value, Style> {
    fn show(&self, value: Value, style: Style);
}
impl<__Context__, Value, Style> CanShow<Value, Style> for __Context__
where
    __Context__: Shower<__Context__, Value, Style>,
{
    fn show(&self, value: Value, style: Style) {
        <__Context__ as Shower<__Context__, Value, Style>>::show(self, value, style)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    Value,
    Style,
>: IsProviderFor<ShowerComponent, __Context__, (Value, Style)> {
    fn show(__context__: &__Context__, value: Value, style: Style);
}
impl<__Provider__, __Context__, Value, Style> Shower<__Context__, Value, Style>
for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (Value, Style)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, Value, Style>,
{
    fn show(__context__: &__Context__, value: Value, style: Style) {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<
            __Context__,
            Value,
            Style,
        >>::show(__context__, value, style)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, Value, Style> Shower<__Context__, Value, Style> for UseContext
where
    __Context__: CanShow<Value, Style>,
{
    fn show(__context__: &__Context__, value: Value, style: Style) {
        <__Context__ as CanShow<Value, Style>>::show(__context__, value, style)
    }
}
impl<
    __Context__,
    Value,
    Style,
> IsProviderFor<ShowerComponent, __Context__, (Value, Style)> for UseContext
where
    __Context__: CanShow<Value, Style>,
{}
impl<
    __Context__,
    Value,
    Style,
    __Components__,
    __Path__,
> Shower<__Context__, Value, Style> for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value.Style)>,
    __Components__: DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value.Style)>>::Output,
    >,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value.Style)>>::Output,
    >>::Delegate: Shower<__Context__, Value, Style>,
{
    fn show(__context__: &__Context__, value: Value, style: Style) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value.Style)>>::Output,
        >>::Delegate as Shower<
            __Context__,
            Value,
            Style,
        >>::show(__context__, value, style)
    }
}
impl<
    __Context__,
    Value,
    Style,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (Value, Style)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value.Style)>,
    __Components__: DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value.Style)>>::Output,
    >,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value.Style)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (Value, Style)>
        + Shower<__Context__, Value, Style>,
{}
pub mod polite {
    use super::*;
    pub struct GreetHello;
    impl<Context> Greeter<Context> for GreetHello {
        fn greet(_context: &Context) {}
    }
}
pub mod casual {
    pub struct GreetHello;
}
pub struct GreetTimes<'a, T: ?Sized, const N: usize>(pub &'a T);
impl<'a, Context, T: ?Sized, const N: usize> Greeter<Context> for GreetTimes<'a, T, N> {
    fn greet(_context: &Context) {}
}
pub struct GreetVia<Inner = UseContext>(pub Inner);
impl<Context, Inner> Greeter<Context> for GreetVia<Inner> {
    fn greet(_context: &Context) {}
}
pub struct ShowAs<Value>(pub Value);
impl<Context, Value, Style> Shower<Context, &'static Value, Style> for ShowAs<Value> {
    fn show(_context: &Context, _value: &'static Value, _style: Style) {}
}
impl<__Context__, Inner> Greeter<__Context__> for GreetTwice<Inner>
where
    Inner: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        Inner::greet(__context__);
        Inner::greet(__context__);
    }
}
impl<__Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetTwice<Inner>
where
    Inner: IsProviderFor<GreeterComponent, __Context__, ()> + Greeter<__Context__>,
{}
///Provider `GreetTwice` for [`Greeter`].
pub struct GreetTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
pub struct App;
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = polite::GreetHello;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    polite::GreetHello: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowAs<Vec<u8>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowAs<Vec<u8>>: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
impl __CheckApp<ShowerComponent, (&'static Vec<u8>, (bool, char))> for App {}
trait CheckOtherProviders<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl CheckOtherProviders<GreeterComponent, App, ()> for GreetTimes<'static, str, 3> {}
impl CheckOtherProviders<GreeterComponent, App, ()> for GreetVia {}
impl CheckOtherProviders<GreeterComponent, App, ()> for GreetTwice<GreetVia<App>> {}
fn main() {}
