#![feature(prelude_import)]
//! Contexts whose wiring looks an abstract type up at a path, and binds nothing there.
//!
//! `App` joins the namespace that holds `HasUnitType`, and `Labels` opens `HasLabelType` and binds
//! its type for `u32` alone. One check of `Labels` is for an array, which a path cannot hold as a
//! segment, since the macro reads its brackets as a list. That error therefore has no help.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasUnitType {
    type Unit;
}
impl<__Context__> HasUnitType for __Context__
where
    __Context__: UnitTypeProvider<__Context__>,
{
    type Unit = <__Context__ as UnitTypeProvider<__Context__>>::Unit;
}
///Provider trait for [`HasUnitType`]. A provider imports this trait's component key, [`UnitTypeProviderComponent`], beside it.
pub trait UnitTypeProvider<
    __Context__,
>: IsProviderFor<UnitTypeProviderComponent, __Context__, ()> {
    type Unit;
}
impl<__Provider__, __Context__> UnitTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<UnitTypeProviderComponent>
        + IsProviderFor<UnitTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UnitTypeProviderComponent,
    >>::Delegate: UnitTypeProvider<__Context__>,
{
    type Unit = <<__Provider__ as DelegateComponent<
        UnitTypeProviderComponent,
    >>::Delegate as UnitTypeProvider<__Context__>>::Unit;
}
mod __has_unit_type {
    ///Component marker for [`HasUnitType`](super::HasUnitType).
    pub struct UnitTypeProviderComponent;
    ///The short name of the key of [`HasUnitType`](super::HasUnitType), for a `type` statement.
    pub mod unit_type_provider {
        ///The short name of [`UnitTypeProviderComponent`](super::UnitTypeProviderComponent), for a `type` statement.
        pub type Unit = super::UnitTypeProviderComponent;
    }
}
pub use __has_unit_type::UnitTypeProviderComponent;
pub use __has_unit_type::unit_type_provider;
impl IsTypeComponent for unit_type_provider::Unit {}
impl<__Context__> UnitTypeProvider<__Context__> for UseContext
where
    __Context__: HasUnitType,
{
    type Unit = <__Context__ as HasUnitType>::Unit;
}
impl<__Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasUnitType,
{}
impl<__Context__, __Components__, __Path__> UnitTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: UnitTypeProvider<__Context__>,
{
    type Unit = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as UnitTypeProvider<__Context__>>::Unit;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
        + UnitTypeProvider<__Context__>,
{}
impl<__Components__> DefaultNamespace<__Components__> for UnitTypeProviderComponent {
    type Delegate = RedirectLookup<
        __Components__,
        Path!(@app.types.UnitTypeProviderComponent),
    >;
}
impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__> {
    type Unit = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = __Type__>,
{
    type Unit = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UnitTypeProviderComponent, Type = __Type__>,
{}
pub trait HasLabelType<Kind> {
    type Label;
}
impl<__Context__, Kind> HasLabelType<Kind> for __Context__
where
    __Context__: LabelTypeProvider<__Context__, Kind>,
{
    type Label = <__Context__ as LabelTypeProvider<__Context__, Kind>>::Label;
}
///Provider trait for [`HasLabelType`]. A provider imports this trait's component key, [`LabelTypeProviderComponent`], beside it.
pub trait LabelTypeProvider<
    __Context__,
    Kind,
>: IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)> {
    type Label;
}
impl<__Provider__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
for __Provider__
where
    __Provider__: DelegateComponent<LabelTypeProviderComponent>
        + IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>,
    <__Provider__ as DelegateComponent<
        LabelTypeProviderComponent,
    >>::Delegate: LabelTypeProvider<__Context__, Kind>,
{
    type Label = <<__Provider__ as DelegateComponent<
        LabelTypeProviderComponent,
    >>::Delegate as LabelTypeProvider<__Context__, Kind>>::Label;
}
mod __has_label_type {
    ///Component marker for [`HasLabelType`](super::HasLabelType).
    pub struct LabelTypeProviderComponent;
    ///The short name of the key of [`HasLabelType`](super::HasLabelType), for a `type` statement.
    pub mod label_type_provider {
        ///The short name of [`LabelTypeProviderComponent`](super::LabelTypeProviderComponent), for a `type` statement.
        pub type Label = super::LabelTypeProviderComponent;
    }
}
pub use __has_label_type::LabelTypeProviderComponent;
pub use __has_label_type::label_type_provider;
impl IsTypeComponent for label_type_provider::Label {}
impl<__Context__, Kind> LabelTypeProvider<__Context__, Kind> for UseContext
where
    __Context__: HasLabelType<Kind>,
{
    type Label = <__Context__ as HasLabelType<Kind>>::Label;
}
impl<__Context__, Kind> IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
for UseContext
where
    __Context__: HasLabelType<Kind>,
{}
impl<__Context__, Kind, __Components__, __Path__> LabelTypeProvider<__Context__, Kind>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Kind)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Kind)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
    >>::Delegate: LabelTypeProvider<__Context__, Kind>,
{
    type Label = <<__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
    >>::Delegate as LabelTypeProvider<__Context__, Kind>>::Label;
}
impl<
    __Context__,
    Kind,
    __Components__,
    __Path__,
> IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Kind)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Kind)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
    >>::Delegate: IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
        + LabelTypeProvider<__Context__, Kind>,
{}
impl<__Type__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
for UseType<__Type__> {
    type Label = __Type__;
}
impl<
    __Type__,
    __Context__,
    Kind,
> IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)> for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, LabelTypeProviderComponent, Type = __Type__>,
{
    type Label = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
    Kind,
> IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, LabelTypeProviderComponent, Type = __Type__>,
{}
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<UnitTypeProviderComponent, ()> for App {}
pub struct Labels;
impl DelegateComponent<LabelTypeProviderComponent> for Labels {
    type Delegate = RedirectLookup<Labels, Path!(@LabelTypeProviderComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LabelTypeProviderComponent, __Context__, __Params__> for Labels
where
    RedirectLookup<
        Labels,
        Path!(@LabelTypeProviderComponent),
    >: IsProviderFor<LabelTypeProviderComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<LabelTypeProviderComponent, PathCons<u32, __Wildcard__>>>
for Labels {
    type Delegate = UseType<String>;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<LabelTypeProviderComponent, PathCons<u32, __Wildcard__>>,
    __Context__,
    __Params__,
> for Labels
where
    UseType<
        String,
    >: IsProviderFor<
        PathCons<LabelTypeProviderComponent, PathCons<u32, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckLabels<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckLabels<LabelTypeProviderComponent, u64> for Labels {}
impl __CheckLabels<LabelTypeProviderComponent, [u8; 2]> for Labels {}
fn main() {}
