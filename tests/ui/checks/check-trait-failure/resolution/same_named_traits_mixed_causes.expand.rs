#![feature(prelude_import)]
//! Two checked components of one name, from two modules, which share one of their causes.
//!
//! Both providers need `Plain`, which `App` lacks, and each reads a field of its own that `App`
//! lacks. The headline names both consumer traits with their modules, and the chain has a step for
//! each.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod metric {
    use cgp::prelude::*;
    pub trait CanMeasure {
        fn measure(&self) -> f64;
    }
    impl<__Context__> CanMeasure for __Context__
    where
        __Context__: Measurer<__Context__>,
    {
        fn measure(&self) -> f64 {
            <__Context__ as Measurer<__Context__>>::measure(self)
        }
    }
    ///Provider trait for [`CanMeasure`]. A provider imports this trait's component key, [`MeasurerComponent`], beside it.
    pub trait Measurer<__Context__>: IsProviderFor<MeasurerComponent, __Context__, ()> {
        fn measure(__context__: &__Context__) -> f64;
    }
    impl<__Provider__, __Context__> Measurer<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<MeasurerComponent>
            + IsProviderFor<MeasurerComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            MeasurerComponent,
        >>::Delegate: Measurer<__Context__>,
    {
        fn measure(__context__: &__Context__) -> f64 {
            <<__Provider__ as DelegateComponent<
                MeasurerComponent,
            >>::Delegate as Measurer<__Context__>>::measure(__context__)
        }
    }
    ///Component marker for [`CanMeasure`].
    pub struct MeasurerComponent;
    impl<__Context__> Measurer<__Context__> for UseContext
    where
        __Context__: CanMeasure,
    {
        fn measure(__context__: &__Context__) -> f64 {
            <__Context__ as CanMeasure>::measure(__context__)
        }
    }
    impl<__Context__> IsProviderFor<MeasurerComponent, __Context__, ()> for UseContext
    where
        __Context__: CanMeasure,
    {}
    impl<__Context__, __Components__, __Path__> Measurer<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Measurer<__Context__>,
    {
        fn measure(__context__: &__Context__) -> f64 {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Measurer<__Context__>>::measure(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<MeasurerComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<MeasurerComponent, __Context__, ()>
            + Measurer<__Context__>,
    {}
}
pub mod imperial {
    use cgp::prelude::*;
    pub trait CanMeasure {
        fn measure(&self) -> u32;
    }
    impl<__Context__> CanMeasure for __Context__
    where
        __Context__: Measurer<__Context__>,
    {
        fn measure(&self) -> u32 {
            <__Context__ as Measurer<__Context__>>::measure(self)
        }
    }
    ///Provider trait for [`CanMeasure`]. A provider imports this trait's component key, [`MeasurerComponent`], beside it.
    pub trait Measurer<__Context__>: IsProviderFor<MeasurerComponent, __Context__, ()> {
        fn measure(__context__: &__Context__) -> u32;
    }
    impl<__Provider__, __Context__> Measurer<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<MeasurerComponent>
            + IsProviderFor<MeasurerComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            MeasurerComponent,
        >>::Delegate: Measurer<__Context__>,
    {
        fn measure(__context__: &__Context__) -> u32 {
            <<__Provider__ as DelegateComponent<
                MeasurerComponent,
            >>::Delegate as Measurer<__Context__>>::measure(__context__)
        }
    }
    ///Component marker for [`CanMeasure`].
    pub struct MeasurerComponent;
    impl<__Context__> Measurer<__Context__> for UseContext
    where
        __Context__: CanMeasure,
    {
        fn measure(__context__: &__Context__) -> u32 {
            <__Context__ as CanMeasure>::measure(__context__)
        }
    }
    impl<__Context__> IsProviderFor<MeasurerComponent, __Context__, ()> for UseContext
    where
        __Context__: CanMeasure,
    {}
    impl<__Context__, __Components__, __Path__> Measurer<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Measurer<__Context__>,
    {
        fn measure(__context__: &__Context__) -> u32 {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Measurer<__Context__>>::measure(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<MeasurerComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<MeasurerComponent, __Context__, ()>
            + Measurer<__Context__>,
    {}
}
pub trait Plain {}
pub mod providers {
    use cgp::prelude::*;
    impl<__Context__> crate::metric::Measurer<__Context__> for MeasureHeight
    where
        CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
        __Context__: crate::Plain,
    {
        fn measure(__context__: &__Context__) -> f64 {
            let height: f64 = <CopyField as ValueGetter<
                __Context__,
                Symbol!("height"),
            >>::get_value(__context__, ::core::marker::PhantomData);
            height
        }
    }
    impl<__Context__> IsProviderFor<crate::metric::MeasurerComponent, __Context__, ()>
    for MeasureHeight
    where
        CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
        __Context__: crate::Plain,
    {}
    ///Provider `MeasureHeight` for [`Measurer`](crate::metric::Measurer).
    pub struct MeasureHeight;
    impl<__Context__> crate::imperial::Measurer<__Context__> for MeasureFeet
    where
        CopyField: ValueGetter<__Context__, Symbol!("feet"), Value = u32>,
        __Context__: crate::Plain,
    {
        fn measure(__context__: &__Context__) -> u32 {
            let feet: u32 = <CopyField as ValueGetter<
                __Context__,
                Symbol!("feet"),
            >>::get_value(__context__, ::core::marker::PhantomData);
            feet
        }
    }
    impl<__Context__> IsProviderFor<crate::imperial::MeasurerComponent, __Context__, ()>
    for MeasureFeet
    where
        CopyField: ValueGetter<__Context__, Symbol!("feet"), Value = u32>,
        __Context__: crate::Plain,
    {}
    ///Provider `MeasureFeet` for [`Measurer`](crate::imperial::Measurer).
    pub struct MeasureFeet;
}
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
impl DelegateComponent<metric::MeasurerComponent> for App {
    type Delegate = providers::MeasureHeight;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<metric::MeasurerComponent, __Context__, __Params__> for App
where
    providers::MeasureHeight: IsProviderFor<
        metric::MeasurerComponent,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<imperial::MeasurerComponent> for App {
    type Delegate = providers::MeasureFeet;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<imperial::MeasurerComponent, __Context__, __Params__> for App
where
    providers::MeasureFeet: IsProviderFor<
        imperial::MeasurerComponent,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<metric::MeasurerComponent, ()> for App {}
impl __CheckApp<imperial::MeasurerComponent, ()> for App {}
fn main() {}
