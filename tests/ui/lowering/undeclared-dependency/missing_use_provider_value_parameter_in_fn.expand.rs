#![feature(prelude_import)]
//! A `#[cgp_fn]` that calls a component's function on its own parameter, `Value::describe`, without
//! a bound on it.
//!
//! `Value` is the type of the values and no inner provider, so the fix is an ordinary bound. In the
//! impl of a `#[cgp_fn]`, nothing tells such a parameter from an inner provider, so the tool
//! reports a `[CGP-E031]` with a wrong help.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
///The trait for the `describe_all` operation.
pub trait DescribeAll<Value> {
    ///The `describe_all` operation.
    fn describe_all(&self, values: &[Value]) -> u32;
}
impl<__Context__, Value> DescribeAll<Value> for __Context__ {
    fn describe_all(&self, values: &[Value]) -> u32 {
        values.iter().map(Value::describe).sum()
    }
}
fn main() {}
