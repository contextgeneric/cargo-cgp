#![feature(prelude_import)]
//! Two components whose providers read one field of the wrong type, each checked on its own.
//!
//! `height` holds an `i32`, and both the area and the volume read it as an `f64`. Each check fails
//! with an `E0271`, whose `[CGP-E004]` headline states the mismatch itself. Such a failure is never
//! merged with another that shares its cause, unlike one whose headline gives way to the cause, so
//! each check keeps a block of its own.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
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
pub trait CanCalculateVolume {
    fn volume(&self) -> f64;
}
impl<__Context__> CanCalculateVolume for __Context__
where
    __Context__: VolumeCalculator<__Context__>,
{
    fn volume(&self) -> f64 {
        <__Context__ as VolumeCalculator<__Context__>>::volume(self)
    }
}
///Provider trait for [`CanCalculateVolume`]. A provider imports this trait's component key, [`VolumeCalculatorComponent`], beside it.
pub trait VolumeCalculator<
    __Context__,
>: IsProviderFor<VolumeCalculatorComponent, __Context__, ()> {
    fn volume(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> VolumeCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<VolumeCalculatorComponent>
        + IsProviderFor<VolumeCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        VolumeCalculatorComponent,
    >>::Delegate: VolumeCalculator<__Context__>,
{
    fn volume(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            VolumeCalculatorComponent,
        >>::Delegate as VolumeCalculator<__Context__>>::volume(__context__)
    }
}
///Component marker for [`CanCalculateVolume`].
pub struct VolumeCalculatorComponent;
impl<__Context__> VolumeCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateVolume,
{
    fn volume(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateVolume>::volume(__context__)
    }
}
impl<__Context__> IsProviderFor<VolumeCalculatorComponent, __Context__, ()>
for UseContext
where
    __Context__: CanCalculateVolume,
{}
impl<__Context__, __Components__, __Path__> VolumeCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: VolumeCalculator<__Context__>,
{
    fn volume(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as VolumeCalculator<__Context__>>::volume(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<VolumeCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<VolumeCalculatorComponent, __Context__, ()>
        + VolumeCalculator<__Context__>,
{}
impl<__Context__> AreaCalculator<__Context__> for RectangleArea
where
    CopyField: ValueGetter<__Context__, Symbol!("width"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{
    fn area(__context__: &__Context__) -> f64 {
        let width: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("width"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let height: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        width * height
    }
}
impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
for RectangleArea
where
    CopyField: ValueGetter<__Context__, Symbol!("width"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{}
///Provider `RectangleArea` for [`AreaCalculator`].
pub struct RectangleArea;
impl<__Context__> VolumeCalculator<__Context__> for BoxVolume
where
    CopyField: ValueGetter<__Context__, Symbol!("depth"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{
    fn volume(__context__: &__Context__) -> f64 {
        let depth: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("depth"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        let height: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        depth * height
    }
}
impl<__Context__> IsProviderFor<VolumeCalculatorComponent, __Context__, ()> for BoxVolume
where
    CopyField: ValueGetter<__Context__, Symbol!("depth"), Value = f64>,
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{}
///Provider `BoxVolume` for [`VolumeCalculator`].
pub struct BoxVolume;
pub struct Parcel {
    pub width: f64,
    pub depth: f64,
    pub height: i32,
}
impl HasField<Symbol!("width")> for Parcel {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &Self::Value {
        &self.width
    }
}
impl HasFieldMut<Symbol!("width")> for Parcel {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &mut Self::Value {
        &mut self.width
    }
}
impl HasField<Symbol!("depth")> for Parcel {
    type Value = f64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("depth")>,
    ) -> &Self::Value {
        &self.depth
    }
}
impl HasFieldMut<Symbol!("depth")> for Parcel {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("depth")>,
    ) -> &mut Self::Value {
        &mut self.depth
    }
}
impl HasField<Symbol!("height")> for Parcel {
    type Value = i32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &Self::Value {
        &self.height
    }
}
impl HasFieldMut<Symbol!("height")> for Parcel {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &mut Self::Value {
        &mut self.height
    }
}
impl DelegateComponent<AreaCalculatorComponent> for Parcel {
    type Delegate = RectangleArea;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Parcel
where
    RectangleArea: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{}
impl DelegateComponent<VolumeCalculatorComponent> for Parcel {
    type Delegate = BoxVolume;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<VolumeCalculatorComponent, __Context__, __Params__> for Parcel
where
    BoxVolume: IsProviderFor<VolumeCalculatorComponent, __Context__, __Params__>,
{}
trait __CheckParcel<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckParcel<AreaCalculatorComponent, ()> for Parcel {}
impl __CheckParcel<VolumeCalculatorComponent, ()> for Parcel {}
fn main() {}
