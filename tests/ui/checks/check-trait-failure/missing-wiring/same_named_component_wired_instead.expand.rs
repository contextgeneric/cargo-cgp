#![feature(prelude_import)]
//! A context that wires another component of the name that it needs.
//!
//! `App` wires `imperial::MeasurerComponent`, and the check needs `metric::MeasurerComponent`. The
//! message says which of the two `App` lacks.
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
impl<__Context__> imperial::Measurer<__Context__> for MeasureFeet {
    fn measure(__context__: &__Context__) -> u32 {
        6
    }
}
impl<__Context__> IsProviderFor<imperial::MeasurerComponent, __Context__, ()>
for MeasureFeet {}
///Provider `MeasureFeet` for [`Measurer`](imperial::Measurer).
pub struct MeasureFeet;
pub struct App;
impl DelegateComponent<imperial::MeasurerComponent> for App {
    type Delegate = MeasureFeet;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<imperial::MeasurerComponent, __Context__, __Params__> for App
where
    MeasureFeet: IsProviderFor<imperial::MeasurerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<metric::MeasurerComponent, ()> for App {}
fn main() {}
