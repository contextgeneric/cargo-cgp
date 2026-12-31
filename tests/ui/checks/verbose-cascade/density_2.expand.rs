#![feature(prelude_import)]
//! The same transitive-path burden as density_1, one layer deeper.
//!
//! Here `AreaCalculatorComponent` is `ScaledArea<RectangleArea>`, so the missing
//! `height` sits several hops below the checked `DensityCalculatorComponent`
//! (Density → Area → ScaledArea → RectangleArea → `height`). The extra higher-order
//! layer lengthens raw rustc's `required for …` chain without adding a cause, showing
//! that chain length tracks graph depth, not mistakes. The tool's tree stays one block,
//! with each failing layer's own missing field as a root cause.
//!
//! CGP error class:
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/verbose-cascade.md.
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
pub trait CanCalculateDensity {
    fn density(&self) -> f64;
}
impl<__Context__> CanCalculateDensity for __Context__
where
    __Context__: DensityCalculator<__Context__>,
{
    fn density(&self) -> f64 {
        <__Context__ as DensityCalculator<__Context__>>::density(self)
    }
}
///Provider trait for [`CanCalculateDensity`]. A provider imports this trait's component key, [`DensityCalculatorComponent`], beside it.
pub trait DensityCalculator<
    __Context__,
>: IsProviderFor<DensityCalculatorComponent, __Context__, ()> {
    fn density(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> DensityCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<DensityCalculatorComponent>
        + IsProviderFor<DensityCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        DensityCalculatorComponent,
    >>::Delegate: DensityCalculator<__Context__>,
{
    fn density(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            DensityCalculatorComponent,
        >>::Delegate as DensityCalculator<__Context__>>::density(__context__)
    }
}
///Component marker for [`CanCalculateDensity`].
pub struct DensityCalculatorComponent;
impl<__Context__> DensityCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateDensity,
{
    fn density(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateDensity>::density(__context__)
    }
}
impl<__Context__> IsProviderFor<DensityCalculatorComponent, __Context__, ()>
for UseContext
where
    __Context__: CanCalculateDensity,
{}
impl<__Context__, __Components__, __Path__> DensityCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: DensityCalculator<__Context__>,
{
    fn density(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as DensityCalculator<__Context__>>::density(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<DensityCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<DensityCalculatorComponent, __Context__, ()>
        + DensityCalculator<__Context__>,
{}
pub trait HasRectangleFields {
    fn width(&self) -> f64;
    fn height(&self) -> f64;
}
impl<__Context__> HasRectangleFields for __Context__
where
    __Context__: HasField<Symbol!("width"), Value = f64>,
    __Context__: HasField<Symbol!("height"), Value = f64>,
{
    fn width(&self) -> f64 {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("width")>),
        )
    }
    fn height(&self) -> f64 {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("height")>),
        )
    }
}
impl<__Context__> AreaCalculator<__Context__> for RectangleArea
where
    __Context__: HasRectangleFields,
{
    fn area(__context__: &__Context__) -> f64 {
        __context__.width() * __context__.height()
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RectangleArea
where
    __Context__: HasRectangleFields,
{}
///Provider `RectangleArea` for [`AreaCalculator`].
pub struct RectangleArea;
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
impl<__Context__, InnerCalculator> AreaCalculator<__Context__>
for ScaledArea<InnerCalculator>
where
    __Context__: HasScaleFactor,
    InnerCalculator: AreaCalculator<__Context__>,
{
    fn area(__context__: &__Context__) -> f64 {
        __context__.scale_factor() * InnerCalculator::area(__context__)
    }
}
impl<
    __Context__,
    InnerCalculator,
> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for ScaledArea<InnerCalculator>
where
    __Context__: HasScaleFactor,
    InnerCalculator: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        + AreaCalculator<__Context__>,
{}
///Provider `ScaledArea` for [`AreaCalculator`].
pub struct ScaledArea<InnerCalculator>(pub ::core::marker::PhantomData<InnerCalculator>);
pub trait HasMass {
    fn mass(&self) -> f64;
}
impl<__Context__> HasMass for __Context__
where
    __Context__: HasField<Symbol!("mass"), Value = f64>,
{
    fn mass(&self) -> f64 {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("mass")>),
        )
    }
}
impl<__Context__> DensityCalculator<__Context__> for DensityFromMassField
where
    __Context__: CanCalculateArea + HasMass,
{
    fn density(__context__: &__Context__) -> f64 {
        __context__.mass() / __context__.area()
    }
}
impl<__Context__> IsProviderFor<DensityCalculatorComponent, __Context__, ()>
for DensityFromMassField
where
    __Context__: CanCalculateArea + HasMass,
{}
///Provider `DensityFromMassField` for [`DensityCalculator`].
pub struct DensityFromMassField;
pub struct Rectangle {
    pub mass: f64,
    pub width: f64,
}
impl HasField<Symbol!("mass")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("mass")>,
    ) -> &Self::Value {
        &self.mass
    }
}
impl HasFieldMut<Symbol!("mass")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("mass")>,
    ) -> &mut Self::Value {
        &mut self.mass
    }
}
impl HasField<Symbol!("width")> for Rectangle {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &Self::Value {
        &self.width
    }
}
impl HasFieldMut<Symbol!("width")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &mut Self::Value {
        &mut self.width
    }
}
impl DelegateComponent<AreaCalculatorComponent> for Rectangle {
    type Delegate = ScaledArea<RectangleArea>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Rectangle
where
    ScaledArea<
        RectangleArea,
    >: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
impl DelegateComponent<DensityCalculatorComponent> for Rectangle {
    type Delegate = DensityFromMassField;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DensityCalculatorComponent, __Context__, __Params__> for Rectangle
where
    DensityFromMassField: IsProviderFor<
        DensityCalculatorComponent,
        __Context__,
        __Params__,
    >,
{}
trait __CheckRectangle<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRectangle<DensityCalculatorComponent, ()> for Rectangle {}
fn main() {}
