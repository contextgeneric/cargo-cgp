#![feature(prelude_import)]
//! Providers whose header gives the component an associated type, `<u8 as HasOutput>::Output`, and
//! that lack the `TagFor<Item>` of the component.
//!
//! rustc resolves the associated type before it reports the bound, so its error is on
//! `TagFor<u16>`. The `[CGP-E036]` recognizes that bound as the requirement, and writes the type as
//! the header does.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<Item> {
    fn tag(&self) -> u8;
}
pub trait HasOutput {
    type Output;
}
impl HasOutput for u8 {
    type Output = u16;
}
pub trait CanGreet<Item>: TagFor<Item> {
    fn greet(&self);
}
impl<__Context__, Item> CanGreet<Item> for __Context__
where
    __Context__: TagFor<Item>,
    __Context__: Greeter<__Context__, Item>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__, Item>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<
    __Context__,
    Item,
>: IsProviderFor<GreeterComponent, __Context__, (Item)>
where
    __Context__: TagFor<Item>,
{
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__, Item> Greeter<__Context__, Item> for __Provider__
where
    __Context__: TagFor<Item>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, (Item)>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__, Item>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__, Item>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__, Item> Greeter<__Context__, Item> for UseContext
where
    __Context__: TagFor<Item>,
    __Context__: CanGreet<Item>,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet<Item>>::greet(__context__)
    }
}
impl<__Context__, Item> IsProviderFor<GreeterComponent, __Context__, (Item)>
for UseContext
where
    __Context__: TagFor<Item>,
    __Context__: CanGreet<Item>,
{}
impl<__Context__, Item, __Components__, __Path__> Greeter<__Context__, Item>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<Item>,
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: Greeter<__Context__, Item>,
{
    fn greet(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Item)>>::Output,
        >>::Delegate as Greeter<__Context__, Item>>::greet(__context__)
    }
}
impl<
    __Context__,
    Item,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, (Item)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<Item>,
    __Path__: ConcatPath<Path!(@Item)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Item)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Item)>>::Output,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, (Item)>
        + Greeter<__Context__, Item>,
{}
impl<__Context__> Greeter<__Context__, <u8 as HasOutput>::Output> for GreetOutput {
    fn greet(__context__: &__Context__) {}
}
impl<
    __Context__,
> IsProviderFor<GreeterComponent, __Context__, (<u8 as HasOutput>::Output)>
for GreetOutput {}
///Provider `GreetOutput` for [`Greeter`].
pub struct GreetOutput;
pub type Outputs = Vec<<u8 as HasOutput>::Output>;
impl<__Context__> Greeter<__Context__, Outputs> for GreetOutputs {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, (Outputs)>
for GreetOutputs {}
///Provider `GreetOutputs` for [`Greeter`].
pub struct GreetOutputs;
fn main() {}
