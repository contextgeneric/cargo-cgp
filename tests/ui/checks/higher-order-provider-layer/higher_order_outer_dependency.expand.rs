#![feature(prelude_import)]
//! The mirror of higher_order_inner_dependency.rs, where the
//! *outer* layer of the same higher-order provider carries the unmet dependency.
//! `ScaledArea<BaseArea>` is wired as there, but here `Rectangle` supplies `base_area`
//! and not `scale_factor`, so the *inner* `BaseArea` layer would succeed and the
//! *outer* `ScaledArea` layer fails on its own `Self: HasScaleFactor`.
//!
//! This fixture pins the contrast with the inner-failure case. Plain `cargo check` puts the
//! `unsatisfied trait bound introduced here` caret on `ScaledArea`'s own `Self: HasScaleFactor`
//! clause, and its `required for …` chain is *shorter*: it reaches `ScaledArea<BaseArea>`'s
//! `IsProviderFor` and stops, never descending into `BaseArea`, because the outer layer fails
//! before it ever delegates inward. The tool's tree shows the same shape: `ScaledArea<BaseArea>`
//! over the missing `scale_factor` field, with no `BaseArea` entry. Read alongside
//! higher_order_inner_dependency.rs, the pair shows that the layer at fault is identified by which
//! provider's `where` clause the caret sits on and how deep the chain runs. This is the check doing
//! its job, not a macro defect.
//!
//! See cgp-knowledge-base/cgp/errors/checks/higher-order-provider-layer.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
impl<__Context__> CanCalculateArea for __Context__
where
    __Context__: AreaCalculator<__Context__>,
{
    fn area(&self) -> f64 {
        <__Context__ as AreaCalculator<__Context__>>::area(self)
    }
}
///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
pub trait AreaCalculator<
    __Context__,
>: IsProviderFor<AreaCalculatorComponent, __Context__, ()> {
    fn area(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        AreaCalculatorComponent,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            AreaCalculatorComponent,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
///Component marker for [`CanCalculateArea`].
pub struct AreaCalculatorComponent;
impl<__Context__> AreaCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateArea,
{
    fn area(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateArea>::area(__context__)
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UseContext
where
    __Context__: CanCalculateArea,
{}
impl<__Context__, __Components__, __Path__> AreaCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as AreaCalculator<__Context__>>::area(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
pub trait HasBaseArea {
    fn base_area(&self) -> f64;
}
impl<__Context__> HasBaseArea for __Context__
where
    __Context__: HasField<Symbol!("base_area"), Value = f64>,
{
    fn base_area(&self) -> f64 {
        copy_value(
            HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("base_area")>,
            ),
        )
    }
}
pub trait HasScaleFactor {
    fn scale_factor(&self) -> f64;
}
impl<__Context__> HasScaleFactor for __Context__
where
    __Context__: HasField<Symbol!("scale_factor"), Value = f64>,
{
    fn scale_factor(&self) -> f64 {
        copy_value(
            HasField::get_field(
                self,
                ::core::marker::PhantomData::<Symbol!("scale_factor")>,
            ),
        )
    }
}
impl<__Context__> AreaCalculator<__Context__> for BaseArea
where
    __Context__: HasBaseArea,
{
    fn area(__context__: &__Context__) -> f64 {
        __context__.base_area()
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for BaseArea
where
    __Context__: HasBaseArea,
{}
///Provider `BaseArea` for [`AreaCalculator`].
pub struct BaseArea;
impl<__Context__, Inner> AreaCalculator<__Context__> for ScaledArea<Inner>
where
    __Context__: HasScaleFactor,
    Inner: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        __context__.scale_factor() * Inner::area(__context__)
    }
}
impl<__Context__, Inner> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for ScaledArea<Inner>
where
    __Context__: HasScaleFactor,
    Inner: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
///Provider `ScaledArea` for [`AreaCalculator`].
pub struct ScaledArea<Inner>(pub ::core::marker::PhantomData<Inner>);
pub struct Rectangle {
    pub base_area: f64,
}
impl HasField<Symbol!("base_area")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("base_area")>,
    ) -> &Self::Value {
        &self.base_area
    }
}
impl HasFieldMut<Symbol!("base_area")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("base_area")>,
    ) -> &mut Self::Value {
        &mut self.base_area
    }
}
impl DelegateComponent<AreaCalculatorComponent> for Rectangle {
    type Delegate = ScaledArea<BaseArea>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Rectangle
where
    ScaledArea<
        BaseArea,
    >: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
trait __CheckRectangle<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRectangle<AreaCalculatorComponent, ()> for Rectangle {}
fn main() {}
