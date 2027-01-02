#![feature(prelude_import)]
//! `UseDynDispatch` wired for an `Arc`, where a method takes the dispatched value by `&mut`.
//!
//! `update` takes `&mut Value`, so `UseDynDispatch` needs a pointer with `DerefMut`, such as a
//! `Box`. An `Arc` gives shared access alone. The entry compiles, and `check_components!` fails on
//! the bound `Arc<dyn DynDispatchUpdater<App>>: DerefMut`, which the tool and rustc both name.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::sync::Arc;
use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;
pub trait CanUpdate<Value> {
    fn update(&self, value: &mut Value);
}
impl<__Context__, Value> CanUpdate<Value> for __Context__
where
    __Context__: Updater<__Context__, Value>,
{
    fn update(&self, value: &mut Value) {
        <__Context__ as Updater<__Context__, Value>>::update(self, value)
    }
}
///Provider trait for [`CanUpdate`]. A provider imports this trait's component key, [`UpdaterComponent`], beside it.
pub trait Updater<
    __Context__,
    Value,
>: IsProviderFor<UpdaterComponent, __Context__, (Value)> {
    fn update(__context__: &__Context__, value: &mut Value);
}
impl<__Provider__, __Context__, Value> Updater<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<UpdaterComponent>
        + IsProviderFor<UpdaterComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        UpdaterComponent,
    >>::Delegate: Updater<__Context__, Value>,
{
    fn update(__context__: &__Context__, value: &mut Value) {
        <<__Provider__ as DelegateComponent<
            UpdaterComponent,
        >>::Delegate as Updater<__Context__, Value>>::update(__context__, value)
    }
}
///Component marker for [`CanUpdate`].
pub struct UpdaterComponent;
///Dyn-compatible trait for the values that a context can pass to [`CanUpdate`]. A context wires [`UpdaterComponent`] to `UseDynDispatch` for a pointer to a trait object of it, such as a `Box`.
pub trait DynDispatchUpdater<__Context__> {
    fn dyn_update(&mut self, __context__: &__Context__);
}
impl<__Context__, Value> DynDispatchUpdater<__Context__> for Value
where
    __Context__: CanUpdate<Value>,
{
    fn dyn_update(&mut self, __context__: &__Context__) {
        <__Context__ as CanUpdate<Value>>::update(__context__, self)
    }
}
impl<__Context__, Value> Updater<__Context__, Value> for UseContext
where
    __Context__: CanUpdate<Value>,
{
    fn update(__context__: &__Context__, value: &mut Value) {
        <__Context__ as CanUpdate<Value>>::update(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<UpdaterComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanUpdate<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Updater<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Updater<__Context__, Value>,
{
    fn update(__context__: &__Context__, value: &mut Value) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate as Updater<__Context__, Value>>::update(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<UpdaterComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<UpdaterComponent, __Context__, (Value)>
        + Updater<__Context__, Value>,
{}
impl<__Context__, Value> Updater<__Context__, Value> for UseDynDispatch
where
    Value: ::core::ops::Deref<Target: DynDispatchUpdater<__Context__>>,
    Value: ::core::ops::DerefMut,
{
    fn update(__context__: &__Context__, value: &mut Value) {
        <<Value as ::core::ops::Deref>::Target as DynDispatchUpdater<
            __Context__,
        >>::dyn_update(::core::ops::DerefMut::deref_mut(value), __context__)
    }
}
impl<__Context__, Value> IsProviderFor<UpdaterComponent, __Context__, (Value)>
for UseDynDispatch
where
    Value: ::core::ops::Deref<Target: DynDispatchUpdater<__Context__>>,
    Value: ::core::ops::DerefMut,
{}
pub struct App;
impl DelegateComponent<UpdaterComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@UpdaterComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<UpdaterComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@UpdaterComponent),
    >: IsProviderFor<UpdaterComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<UpdaterComponent, PathCons<Arc<dyn DynDispatchUpdater<App>>, __Wildcard__>>,
> for App {
    type Delegate = UseDynDispatch;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<UpdaterComponent, PathCons<Arc<dyn DynDispatchUpdater<App>>, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    UseDynDispatch: IsProviderFor<
        PathCons<
            UpdaterComponent,
            PathCons<Arc<dyn DynDispatchUpdater<App>>, __Wildcard__>,
        >,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<UpdaterComponent, Arc<dyn DynDispatchUpdater<App>>> for App {}
fn main() {}
