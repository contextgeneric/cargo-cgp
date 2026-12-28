#![feature(prelude_import)]
//! A component without `#[derive_dyn]` that is wired to `UseDyn`, beside another one of its name.
//!
//! `App` wires `metric::MeasurerComponent`, whose trait is not dispatched at runtime. The `help`
//! asks for the attribute on `metric::CanMeasure`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::UseDyn;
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
pub struct App {
    pub measurer: u8,
}
impl HasField<Symbol!("measurer")> for App {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("measurer")>,
    ) -> &Self::Value {
        &self.measurer
    }
}
impl HasFieldMut<Symbol!("measurer")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("measurer")>,
    ) -> &mut Self::Value {
        &mut self.measurer
    }
}
impl DelegateComponent<metric::MeasurerComponent> for App {
    type Delegate = UseDyn<Symbol!("measurer")>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<metric::MeasurerComponent, __Context__, __Params__> for App
where
    UseDyn<
        Symbol!("measurer"),
    >: IsProviderFor<metric::MeasurerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<metric::MeasurerComponent, ()> for App {}
fn main() {}
