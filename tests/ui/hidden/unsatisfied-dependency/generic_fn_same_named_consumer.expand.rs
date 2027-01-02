#![feature(prelude_import)]
//! A generic function that calls a consumer method without its bound, beside a trait of one name.
//!
//! `run` needs `C: metric::CanMeasure`, and `imperial` declares another `CanMeasure`. The message
//! and its `help` name the bound `metric::CanMeasure`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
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
        fn gauge(&self) -> u32;
    }
    impl<__Context__> CanMeasure for __Context__
    where
        __Context__: Measurer<__Context__>,
    {
        fn gauge(&self) -> u32 {
            <__Context__ as Measurer<__Context__>>::gauge(self)
        }
    }
    ///Provider trait for [`CanMeasure`]. A provider imports this trait's component key, [`MeasurerComponent`], beside it.
    pub trait Measurer<__Context__>: IsProviderFor<MeasurerComponent, __Context__, ()> {
        fn gauge(__context__: &__Context__) -> u32;
    }
    impl<__Provider__, __Context__> Measurer<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<MeasurerComponent>
            + IsProviderFor<MeasurerComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            MeasurerComponent,
        >>::Delegate: Measurer<__Context__>,
    {
        fn gauge(__context__: &__Context__) -> u32 {
            <<__Provider__ as DelegateComponent<
                MeasurerComponent,
            >>::Delegate as Measurer<__Context__>>::gauge(__context__)
        }
    }
    ///Component marker for [`CanMeasure`].
    pub struct MeasurerComponent;
    impl<__Context__> Measurer<__Context__> for UseContext
    where
        __Context__: CanMeasure,
    {
        fn gauge(__context__: &__Context__) -> u32 {
            <__Context__ as CanMeasure>::gauge(__context__)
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
        fn gauge(__context__: &__Context__) -> u32 {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Measurer<__Context__>>::gauge(__context__)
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
pub use metric::{CanMeasure, Measurer};
pub fn run<C>(context: &C) -> f64 {
    context.measure()
}
fn main() {}
