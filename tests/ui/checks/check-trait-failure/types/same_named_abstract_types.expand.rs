#![feature(prelude_import)]
//! Two abstract-type traits of one name, of which one gives another type than a provider needs.
//!
//! `ReportBoth` needs `metric::HasUnitType` to give an `f64`, which it does, and
//! `imperial::HasUnitType` to give a `u32`, where `App` wires a `u8`. The message names the trait
//! with its module.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod metric {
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
    impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__> {
        type Unit = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            UnitTypeProviderComponent,
            Type = __Type__,
        >,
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
        __Provider__: TypeProvider<
            __Context__,
            UnitTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub mod imperial {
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
    impl<__Type__, __Context__> UnitTypeProvider<__Context__> for UseType<__Type__> {
        type Unit = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<UnitTypeProviderComponent, __Context__, ()>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> UnitTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            UnitTypeProviderComponent,
            Type = __Type__,
        >,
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
        __Provider__: TypeProvider<
            __Context__,
            UnitTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub trait CanReport {
    fn report(&self);
}
impl<__Context__> CanReport for __Context__
where
    __Context__: Reporter<__Context__>,
{
    fn report(&self) {
        <__Context__ as Reporter<__Context__>>::report(self)
    }
}
///Provider trait for [`CanReport`]. A provider imports this trait's component key, [`ReporterComponent`], beside it.
pub trait Reporter<__Context__>: IsProviderFor<ReporterComponent, __Context__, ()> {
    fn report(__context__: &__Context__);
}
impl<__Provider__, __Context__> Reporter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReporterComponent>
        + IsProviderFor<ReporterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ReporterComponent,
    >>::Delegate: Reporter<__Context__>,
{
    fn report(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            ReporterComponent,
        >>::Delegate as Reporter<__Context__>>::report(__context__)
    }
}
///Component marker for [`CanReport`].
pub struct ReporterComponent;
impl<__Context__> Reporter<__Context__> for UseContext
where
    __Context__: CanReport,
{
    fn report(__context__: &__Context__) {
        <__Context__ as CanReport>::report(__context__)
    }
}
impl<__Context__> IsProviderFor<ReporterComponent, __Context__, ()> for UseContext
where
    __Context__: CanReport,
{}
impl<__Context__, __Components__, __Path__> Reporter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reporter<__Context__>,
{
    fn report(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Reporter<__Context__>>::report(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ReporterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ReporterComponent, __Context__, ()>
        + Reporter<__Context__>,
{}
impl<__Context__> Reporter<__Context__> for ReportBoth
where
    __Context__: metric::HasUnitType<Unit = f64> + imperial::HasUnitType<Unit = u32>,
{
    fn report(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<ReporterComponent, __Context__, ()> for ReportBoth
where
    __Context__: metric::HasUnitType<Unit = f64> + imperial::HasUnitType<Unit = u32>,
{}
///Provider `ReportBoth` for [`Reporter`].
pub struct ReportBoth;
pub struct App;
impl DelegateComponent<ReporterComponent> for App {
    type Delegate = ReportBoth;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReporterComponent, __Context__, __Params__> for App
where
    ReportBoth: IsProviderFor<ReporterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<metric::UnitTypeProviderComponent> for App {
    type Delegate = UseType<f64>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<metric::UnitTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<
        f64,
    >: IsProviderFor<metric::UnitTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<imperial::UnitTypeProviderComponent> for App {
    type Delegate = UseType<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<imperial::UnitTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<
        u8,
    >: IsProviderFor<imperial::UnitTypeProviderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ReporterComponent, ()> for App {}
fn main() {}
