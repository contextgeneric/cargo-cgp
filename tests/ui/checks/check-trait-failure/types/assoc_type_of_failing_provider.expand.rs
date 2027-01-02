#![feature(prelude_import)]
//! A provider that compares two associated types, one of them from a component that fails.
//!
//! `UseMade` needs `Goal` to be the type that `CanMake` gives. `MakeFromSeed` gives a `u16`, but it
//! reads a `seed` that `App` lacks, so `App` does not implement `CanMake` and its `Made` stands for
//! no type. The comparison fails for that alone, and the tool reports the missing `seed`. It says
//! nothing of `Goal`, since it cannot tell which type is wanted there.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanMake {
    type Made;
    fn make(&self) -> Self::Made;
}
impl<__Context__> CanMake for __Context__
where
    __Context__: Maker<__Context__>,
{
    type Made = <__Context__ as Maker<__Context__>>::Made;
    fn make(&self) -> Self::Made {
        <__Context__ as Maker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()> {
    type Made;
    fn make(__context__: &__Context__) -> Self::Made;
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<MakerComponent>>::Delegate: Maker<__Context__>,
{
    type Made = <<__Provider__ as DelegateComponent<
        MakerComponent,
    >>::Delegate as Maker<__Context__>>::Made;
    fn make(__context__: &__Context__) -> Self::Made {
        <<__Provider__ as DelegateComponent<
            MakerComponent,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__> Maker<__Context__> for UseContext
where
    __Context__: CanMake,
{
    type Made = <__Context__ as CanMake>::Made;
    fn make(__context__: &__Context__) -> Self::Made {
        <__Context__ as CanMake>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Maker<__Context__>,
{
    type Made = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Maker<__Context__>>::Made;
    fn make(__context__: &__Context__) -> Self::Made {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
pub trait HasGoal {
    type Goal;
}
pub trait CanFinish {
    fn finish(&self);
}
impl<__Context__> CanFinish for __Context__
where
    __Context__: Finisher<__Context__>,
{
    fn finish(&self) {
        <__Context__ as Finisher<__Context__>>::finish(self)
    }
}
///Provider trait for [`CanFinish`]. A provider imports this trait's component key, [`FinisherComponent`], beside it.
pub trait Finisher<__Context__>: IsProviderFor<FinisherComponent, __Context__, ()> {
    fn finish(__context__: &__Context__);
}
impl<__Provider__, __Context__> Finisher<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FinisherComponent>
        + IsProviderFor<FinisherComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FinisherComponent,
    >>::Delegate: Finisher<__Context__>,
{
    fn finish(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            FinisherComponent,
        >>::Delegate as Finisher<__Context__>>::finish(__context__)
    }
}
///Component marker for [`CanFinish`].
pub struct FinisherComponent;
impl<__Context__> Finisher<__Context__> for UseContext
where
    __Context__: CanFinish,
{
    fn finish(__context__: &__Context__) {
        <__Context__ as CanFinish>::finish(__context__)
    }
}
impl<__Context__> IsProviderFor<FinisherComponent, __Context__, ()> for UseContext
where
    __Context__: CanFinish,
{}
impl<__Context__, __Components__, __Path__> Finisher<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Finisher<__Context__>,
{
    fn finish(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Finisher<__Context__>>::finish(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FinisherComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FinisherComponent, __Context__, ()>
        + Finisher<__Context__>,
{}
impl<__Context__> Maker<__Context__> for MakeFromSeed
where
    CopyField: ValueGetter<__Context__, Symbol!("seed"), Value = u16>,
{
    type Made = u16;
    fn make(__context__: &__Context__) -> u16 {
        let seed: u16 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("seed"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        seed
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for MakeFromSeed
where
    CopyField: ValueGetter<__Context__, Symbol!("seed"), Value = u16>,
{}
///Provider `MakeFromSeed` for [`Maker`].
pub struct MakeFromSeed;
impl<__Context__> Finisher<__Context__> for UseMade
where
    __Context__: HasGoal<Goal = <__Context__ as CanMake>::Made>,
    __Context__: CanMake,
{
    fn finish(__context__: &__Context__) {
        __context__.make();
    }
}
impl<__Context__> IsProviderFor<FinisherComponent, __Context__, ()> for UseMade
where
    __Context__: HasGoal<Goal = <__Context__ as CanMake>::Made>,
    __Context__: CanMake,
{}
///Provider `UseMade` for [`Finisher`].
pub struct UseMade;
pub struct App {
    pub name: String,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl HasGoal for App {
    type Goal = u8;
}
impl DelegateComponent<MakerComponent> for App {
    type Delegate = MakeFromSeed;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<MakerComponent, __Context__, __Params__> for App
where
    MakeFromSeed: IsProviderFor<MakerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<FinisherComponent> for App {
    type Delegate = UseMade;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FinisherComponent, __Context__, __Params__> for App
where
    UseMade: IsProviderFor<FinisherComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<FinisherComponent, ()> for App {}
fn main() {}
