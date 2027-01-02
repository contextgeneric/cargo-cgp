#![feature(prelude_import)]
//! Type parameters of values, through which a definition calls a function that one provider trait
//! declares.
//!
//! No attribute imports such a parameter, so the fix is an ordinary bound. The tool leaves rustc's
//! errors, whose suggestions write that bound: for the parameter of a component whose function is
//! passed on, which stands inside an argument of the component's trait, and for that of a function
//! in a `#[cgp_module]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanDescribe {
    fn describe(&self) -> u32;
}
impl<__Context__> CanDescribe for __Context__
where
    __Context__: Describer<__Context__>,
{
    fn describe(&self) -> u32 {
        <__Context__ as Describer<__Context__>>::describe(self)
    }
}
///Provider trait for [`CanDescribe`]. A provider imports this trait's component key, [`DescriberComponent`], beside it.
pub trait Describer<__Context__>: IsProviderFor<DescriberComponent, __Context__, ()> {
    fn describe(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Describer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<DescriberComponent>
        + IsProviderFor<DescriberComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        DescriberComponent,
    >>::Delegate: Describer<__Context__>,
{
    fn describe(__context__: &__Context__) -> u32 {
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
    fn describe(__context__: &__Context__) -> u32 {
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
    fn describe(__context__: &__Context__) -> u32 {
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
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> u32;
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: Shower<__Context__, Value>,
{
    fn show(&self, value: &Value) -> u32 {
        <__Context__ as Shower<__Context__, Value>>::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    Value,
>: IsProviderFor<ShowerComponent, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: &Value) -> u32;
}
impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: &Value) -> u32 {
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
    fn show(__context__: &__Context__, value: &Value) -> u32 {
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
    fn show(__context__: &__Context__, value: &Value) -> u32 {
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
impl<__Context__, Inner, Value> Shower<__Context__, Vec<Value>> for ShowAll<Inner>
where
    Inner: Describer<__Context__>,
{
    fn show(__context__: &__Context__, values: &Vec<Value>) -> u32 {
        Inner::describe(__context__) + values.iter().map(Value::describe).sum::<u32>()
    }
}
impl<__Context__, Inner, Value> IsProviderFor<ShowerComponent, __Context__, (Vec<Value>)>
for ShowAll<Inner>
where
    Inner: Describer<__Context__>,
{}
///Provider `ShowAll` for [`Shower`].
pub struct ShowAll<Inner>(pub ::core::marker::PhantomData<Inner>);
mod values {
    ///The trait for the `values` module.
    pub trait Values {
        ///The `describe_one` operation.
        fn describe_one<Value>(&self, value: &Value) -> u32;
    }
    impl<__Context__> Values for __Context__ {
        fn describe_one<Value>(&self, value: &Value) -> u32 {
            Value::describe(value)
        }
    }
}
pub use values::*;
fn main() {}
