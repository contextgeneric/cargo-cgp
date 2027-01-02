#![feature(prelude_import)]
//! Fields of another type than a provider requires, where the required types are lists that hold a
//! function type.
//!
//! The tool writes a type-level list back as the `Product![…]` of the program. The `>` of the arrow
//! in `fn(u8) -> u8` closes no bracket, so the messages show both lists as the program writes them.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanRunSteps {
    fn run_steps(&self);
}
impl<__Context__> CanRunSteps for __Context__
where
    __Context__: Runner<__Context__>,
{
    fn run_steps(&self) {
        <__Context__ as Runner<__Context__>>::run_steps(self)
    }
}
///Provider trait for [`CanRunSteps`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
    fn run_steps(__context__: &__Context__);
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn run_steps(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::run_steps(__context__)
    }
}
///Component marker for [`CanRunSteps`].
pub struct RunnerComponent;
impl<__Context__> Runner<__Context__> for UseContext
where
    __Context__: CanRunSteps,
{
    fn run_steps(__context__: &__Context__) {
        <__Context__ as CanRunSteps>::run_steps(__context__)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: CanRunSteps,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
{
    fn run_steps(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Runner<__Context__>>::run_steps(__context__)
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
impl<__Context__> Runner<__Context__> for RunSteps
where
    __Context__: HasField<Symbol!("steps"), Value = Product![fn (u8) -> u8]>,
{
    fn run_steps(__context__: &__Context__) {
        let steps: &Product![fn (u8) -> u8] = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("steps")>,
        );
        let _ = steps;
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunSteps
where
    __Context__: HasField<Symbol!("steps"), Value = Product![fn (u8) -> u8]>,
{}
///Provider `RunSteps` for [`Runner`].
pub struct RunSteps;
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
impl<__Context__> Finisher<__Context__> for FinishAll
where
    __Context__: HasField<
        Symbol!("finish"),
        Value = Product![fn (u8) -> Vec<u8>, String],
    >,
{
    fn finish(__context__: &__Context__) {
        let finish: &Product![fn (u8) -> Vec<u8>, String] = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("finish")>,
        );
        let _ = finish;
    }
}
impl<__Context__> IsProviderFor<FinisherComponent, __Context__, ()> for FinishAll
where
    __Context__: HasField<
        Symbol!("finish"),
        Value = Product![fn (u8) -> Vec<u8>, String],
    >,
{}
///Provider `FinishAll` for [`Finisher`].
pub struct FinishAll;
pub struct App {
    pub steps: u32,
    pub finish: u32,
}
impl HasField<Symbol!("steps")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("steps")>,
    ) -> &Self::Value {
        &self.steps
    }
}
impl HasFieldMut<Symbol!("steps")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("steps")>,
    ) -> &mut Self::Value {
        &mut self.steps
    }
}
impl HasField<Symbol!("finish")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("finish")>,
    ) -> &Self::Value {
        &self.finish
    }
}
impl HasFieldMut<Symbol!("finish")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("finish")>,
    ) -> &mut Self::Value {
        &mut self.finish
    }
}
impl DelegateComponent<RunnerComponent> for App {
    type Delegate = RunSteps;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RunnerComponent, __Context__, __Params__> for App
where
    RunSteps: IsProviderFor<RunnerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<FinisherComponent> for App {
    type Delegate = FinishAll;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FinisherComponent, __Context__, __Params__> for App
where
    FinishAll: IsProviderFor<FinisherComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RunnerComponent, ()> for App {}
impl __CheckApp<FinisherComponent, ()> for App {}
fn main() {}
