#![feature(prelude_import)]
//! Bounds that name a consumer trait, in the shape of an inner provider's bound and beside it.
//!
//! `GreetBoth` names `CanGreet` as the second trait of its inner bound, among bounds of other
//! kinds, and `MapThrough` writes the context in a `where` clause, with an associated type that the
//! help keeps. Both are `[CGP-E034]`. The others keep rustc's `E0107`. The first argument of
//! `GreetWritten`'s bound is no context, `GreetBoxed` bounds `Box<Inner>` and no parameter, and the
//! header of `MapExplicit` names its context, so the tool does not know it as a `#[cgp_impl]`.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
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
pub trait CanLeave {
    fn leave(&self);
}
impl<__Context__> CanLeave for __Context__
where
    __Context__: Farewell<__Context__>,
{
    fn leave(&self) {
        <__Context__ as Farewell<__Context__>>::leave(self)
    }
}
///Provider trait for [`CanLeave`]. A provider imports this trait's component key, [`FarewellComponent`], beside it.
pub trait Farewell<__Context__>: IsProviderFor<FarewellComponent, __Context__, ()> {
    fn leave(__context__: &__Context__);
}
impl<__Provider__, __Context__> Farewell<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FarewellComponent>
        + IsProviderFor<FarewellComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FarewellComponent,
    >>::Delegate: Farewell<__Context__>,
{
    fn leave(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            FarewellComponent,
        >>::Delegate as Farewell<__Context__>>::leave(__context__)
    }
}
///Component marker for [`CanLeave`].
pub struct FarewellComponent;
impl<__Context__> Farewell<__Context__> for UseContext
where
    __Context__: CanLeave,
{
    fn leave(__context__: &__Context__) {
        <__Context__ as CanLeave>::leave(__context__)
    }
}
impl<__Context__> IsProviderFor<FarewellComponent, __Context__, ()> for UseContext
where
    __Context__: CanLeave,
{}
impl<__Context__, __Components__, __Path__> Farewell<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Farewell<__Context__>,
{
    fn leave(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Farewell<__Context__>>::leave(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FarewellComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FarewellComponent, __Context__, ()>
        + Farewell<__Context__>,
{}
pub trait CanMap<Input> {
    type Output;
    fn map(&self, input: Input) -> Self::Output;
}
impl<__Context__, Input> CanMap<Input> for __Context__
where
    __Context__: Mapper<__Context__, Input>,
{
    type Output = <__Context__ as Mapper<__Context__, Input>>::Output;
    fn map(&self, input: Input) -> Self::Output {
        <__Context__ as Mapper<__Context__, Input>>::map(self, input)
    }
}
///Provider trait for [`CanMap`]. A provider imports this trait's component key, [`MapperComponent`], beside it.
pub trait Mapper<
    __Context__,
    Input,
>: IsProviderFor<MapperComponent, __Context__, (Input)> {
    type Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output;
}
impl<__Provider__, __Context__, Input> Mapper<__Context__, Input> for __Provider__
where
    __Provider__: DelegateComponent<MapperComponent>
        + IsProviderFor<MapperComponent, __Context__, (Input)>,
    <__Provider__ as DelegateComponent<
        MapperComponent,
    >>::Delegate: Mapper<__Context__, Input>,
{
    type Output = <<__Provider__ as DelegateComponent<
        MapperComponent,
    >>::Delegate as Mapper<__Context__, Input>>::Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output {
        <<__Provider__ as DelegateComponent<
            MapperComponent,
        >>::Delegate as Mapper<__Context__, Input>>::map(__context__, input)
    }
}
///Component marker for [`CanMap`].
pub struct MapperComponent;
impl<__Context__, Input> Mapper<__Context__, Input> for UseContext
where
    __Context__: CanMap<Input>,
{
    type Output = <__Context__ as CanMap<Input>>::Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output {
        <__Context__ as CanMap<Input>>::map(__context__, input)
    }
}
impl<__Context__, Input> IsProviderFor<MapperComponent, __Context__, (Input)>
for UseContext
where
    __Context__: CanMap<Input>,
{}
impl<__Context__, Input, __Components__, __Path__> Mapper<__Context__, Input>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Input)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Input)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate: Mapper<__Context__, Input>,
{
    type Output = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate as Mapper<__Context__, Input>>::Output;
    fn map(__context__: &__Context__, input: Input) -> Self::Output {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Input)>>::Output,
        >>::Delegate as Mapper<__Context__, Input>>::map(__context__, input)
    }
}
impl<
    __Context__,
    Input,
    __Components__,
    __Path__,
> IsProviderFor<MapperComponent, __Context__, (Input)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Input)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Input)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Input)>>::Output,
    >>::Delegate: IsProviderFor<MapperComponent, __Context__, (Input)>
        + Mapper<__Context__, Input>,
{}
impl<'a, 'b, __Context__, Inner> Greeter<__Context__> for GreetBoth<'a, 'b, Inner>
where
    'b: 'a,
    Inner: 'static + Clone,
    Vec<Inner>: Clone,
    Inner: Farewell<__Context__> + CanGreet<__Context__>,
{
    fn greet(__context__: &__Context__) {}
}
impl<'a, 'b, __Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetBoth<'a, 'b, Inner>
where
    'b: 'a,
    Inner: 'static + Clone,
    Vec<Inner>: Clone,
    Inner: Farewell<__Context__> + CanGreet<__Context__>,
{}
///Provider `GreetBoth` for [`Greeter`].
pub struct GreetBoth<'a, 'b, Inner>(
    pub ::core::marker::PhantomData<(Life<'a>, Life<'b>, Inner)>,
);
impl<__Context__, Inner, Input> Mapper<__Context__, Input> for MapThrough<Inner>
where
    Inner: CanMap<__Context__, Input, Output = u32>,
{
    type Output = u32;
    fn map(__context__: &__Context__, _input: Input) -> u32 {
        1
    }
}
impl<__Context__, Inner, Input> IsProviderFor<MapperComponent, __Context__, (Input)>
for MapThrough<Inner>
where
    Inner: CanMap<__Context__, Input, Output = u32>,
{}
///Provider `MapThrough` for [`Mapper`].
pub struct MapThrough<Inner>(pub ::core::marker::PhantomData<Inner>);
impl<__Context__, Inner> Greeter<__Context__> for GreetWritten<Inner>
where
    Inner: CanGreet<u32>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetWritten<Inner>
where
    Inner: CanGreet<u32>,
{}
///Provider `GreetWritten` for [`Greeter`].
pub struct GreetWritten<Inner>(pub ::core::marker::PhantomData<Inner>);
impl<__Context__, Inner> Greeter<__Context__> for GreetBoxed<Inner>
where
    Box<Inner>: CanGreet<__Context__>,
{
    fn greet(__context__: &__Context__) {}
}
impl<__Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetBoxed<Inner>
where
    Box<Inner>: CanGreet<__Context__>,
{}
///Provider `GreetBoxed` for [`Greeter`].
pub struct GreetBoxed<Inner>(pub ::core::marker::PhantomData<Inner>);
impl<Context, Inner, Input> Mapper<Context, Input> for MapExplicit<Inner>
where
    Inner: CanMap<Context, Input>,
{
    type Output = u32;
    fn map(__context__: &Context, _input: Input) -> u32 {
        1
    }
}
impl<Context, Inner, Input> IsProviderFor<MapperComponent, Context, (Input)>
for MapExplicit<Inner>
where
    Inner: CanMap<Context, Input>,
{}
///Provider `MapExplicit` for [`Mapper`].
pub struct MapExplicit<Inner>(pub ::core::marker::PhantomData<Inner>);
fn main() {}
