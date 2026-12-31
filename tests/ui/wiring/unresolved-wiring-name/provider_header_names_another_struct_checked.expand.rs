#![feature(prelude_import)]
//! Provider headers whose derived component name is another struct of the program, with the
//! providers wired and checked.
//!
//! Each header is `[CGP-E070]`, whose `help` names the key in the attribute. The macro wrote the
//! provider's `IsProviderFor` impl for the other struct, so the checks of `GreetKey` and `ShowKey`
//! fail for that alone and get no report of their own. `GreetWith` is no provider of `Runner` in
//! any case, which the last error says.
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
pub trait CanRun {
    fn run(&self);
}
impl<__Context__> CanRun for __Context__
where
    __Context__: Runner<__Context__>,
{
    fn run(&self) {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
    fn run(__context__: &__Context__);
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
///Component marker for [`CanRun`].
pub struct RunnerComponent;
impl<__Context__> Runner<__Context__> for UseContext
where
    __Context__: CanRun,
{
    fn run(__context__: &__Context__) {
        <__Context__ as CanRun>::run(__context__)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: CanRun,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RunnerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
pub struct GreeterComponent;
pub struct ShowerComponent<Style>(pub Style);
impl<__Context__, T> Greeter<__Context__> for GreetWith<T> {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__, T> IsProviderFor<GreeterComponent, __Context__, ()> for GreetWith<T> {}
///Provider `GreetWith` for [`Greeter`].
pub struct GreetWith<T>(pub ::core::marker::PhantomData<T>);
impl<__Context__, Value> Shower<__Context__, Value> for ShowAs<Value> {
    fn show(__context__: &__Context__, _value: Value) {}
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for ShowAs<Value> {}
///Provider `ShowAs` for [`Shower`].
pub struct ShowAs<Value>(pub ::core::marker::PhantomData<Value>);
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
    type Delegate = ShowAs<u8>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<ShowKey, __Context__, __Params__>
for App
where
    ShowAs<u8>: IsProviderFor<ShowKey, __Context__, __Params__>,
{}
impl DelegateComponent<RunnerComponent> for App {
    type Delegate = GreetWith<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RunnerComponent, __Context__, __Params__> for App
where
    GreetWith<u8>: IsProviderFor<RunnerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreetKey, ()> for App {}
impl __CheckApp<ShowKey, u8> for App {}
impl __CheckApp<RunnerComponent, ()> for App {}
fn main() {}
