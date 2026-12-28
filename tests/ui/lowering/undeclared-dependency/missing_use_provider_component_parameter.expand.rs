#![feature(prelude_import)]
//! Providers that call a function on the component's own parameter, `Value::describe(value)`,
//! without a bound on it.
//!
//! `Value` is the type that the component shows and no inner provider, so the fix is an ordinary
//! bound. The tool leaves rustc's errors, whose suggestions write that bound, for `describe`, which
//! a component declares, and for `count_up`, which a `#[cgp_fn]` declares.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanDescribe {
    fn describe(&self) -> String;
}
impl<__Context__> CanDescribe for __Context__
where
    __Context__: Describer<__Context__>,
{
    fn describe(&self) -> String {
        <__Context__ as Describer<__Context__>>::describe(self)
    }
}
///Provider trait for [`CanDescribe`]. A provider imports this trait's component key, [`DescriberComponent`], beside it.
pub trait Describer<__Context__>: IsProviderFor<DescriberComponent, __Context__, ()> {
    fn describe(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Describer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<DescriberComponent>
        + IsProviderFor<DescriberComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        DescriberComponent,
    >>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            DescriberComponent,
        >>::Delegate as Describer<__Context__>>::describe(__context__)
    }
}
///Component marker for [`CanDescribe`].
pub struct DescriberComponent;
impl<__Context__> Describer<__Context__> for UseContext
where
    __Context__: CanDescribe,
{
    fn describe(__context__: &__Context__) -> String {
        <__Context__ as CanDescribe>::describe(__context__)
    }
}
impl<__Context__> IsProviderFor<DescriberComponent, __Context__, ()> for UseContext
where
    __Context__: CanDescribe,
{}
impl<__Context__, __Components__, __Path__> Describer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Describer<__Context__>>::describe(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<DescriberComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<DescriberComponent, __Context__, ()>
        + Describer<__Context__>,
{}
///The trait for the `count_up` operation.
pub trait CountUp {
    ///The `count_up` operation.
    fn count_up(&self) -> u64;
}
impl<__Context__> CountUp for __Context__
where
    Self: HasField<Symbol!("count"), Value = u64>,
{
    fn count_up(&self) -> u64 {
        let count: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: Shower<__Context__, Value>,
{
    fn show(&self, value: &Value) -> String {
        <__Context__ as Shower<__Context__, Value>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    Value,
>: IsProviderFor<ShowerComponent, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: &Value) -> String;
}
impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__, Value>>::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, Value> Shower<__Context__, Value> for UseContext
where
    __Context__: CanShow<Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> String {
        <__Context__ as CanShow<Value>>::show(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for UseContext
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
    fn show(__context__: &__Context__, value: &Value) -> String {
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
> IsProviderFor<ShowerComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (Value)>
        + Shower<__Context__, Value>,
{}
impl<__Context__, Value> Shower<__Context__, Value> for ShowDescribed {
    fn show(__context__: &__Context__, value: &Value) -> String {
        Value::describe(value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for ShowDescribed {}
///Provider `ShowDescribed` for [`Shower`].
pub struct ShowDescribed;
impl<__Context__, Value> Shower<__Context__, Value> for ShowCounted {
    fn show(__context__: &__Context__, value: &Value) -> String {
        Value::count_up(value).to_string()
    }
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for ShowCounted {}
///Provider `ShowCounted` for [`Shower`].
pub struct ShowCounted;
fn main() {}
