#![feature(prelude_import)]
//! A missing field whose name is one letter long, on a struct with other fields of one letter.
//!
//! `Point` has `x` and `y`, and `LenFromZ` reads `z`. Any two names of one letter are one edit
//! apart, so neither field is a likely slip of `z`, and only the missing field is to be reported.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCalculateLen {
    fn len(&self) -> f64;
}
impl<__Context__> CanCalculateLen for __Context__
where
    __Context__: LenCalculator<__Context__>,
{
    fn len(&self) -> f64 {
        <__Context__ as LenCalculator<__Context__>>::len(self)
    }
}
///Provider trait for [`CanCalculateLen`]. A provider imports this trait's component key, [`LenCalculatorComponent`], beside it.
pub trait LenCalculator<
    __Context__,
>: IsProviderFor<LenCalculatorComponent, __Context__, ()> {
    fn len(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> LenCalculator<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LenCalculatorComponent>
        + IsProviderFor<LenCalculatorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LenCalculatorComponent,
    >>::Delegate: LenCalculator<__Context__>,
{
    fn len(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            LenCalculatorComponent,
        >>::Delegate as LenCalculator<__Context__>>::len(__context__)
    }
}
///Component marker for [`CanCalculateLen`].
pub struct LenCalculatorComponent;
impl<__Context__> LenCalculator<__Context__> for UseContext
where
    __Context__: CanCalculateLen,
{
    fn len(__context__: &__Context__) -> f64 {
        <__Context__ as CanCalculateLen>::len(__context__)
    }
}
impl<__Context__> IsProviderFor<LenCalculatorComponent, __Context__, ()> for UseContext
where
    __Context__: CanCalculateLen,
{}
impl<__Context__, __Components__, __Path__> LenCalculator<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: LenCalculator<__Context__>,
{
    fn len(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as LenCalculator<__Context__>>::len(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LenCalculatorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LenCalculatorComponent, __Context__, ()>
        + LenCalculator<__Context__>,
{}
impl<__Context__> LenCalculator<__Context__> for LenFromZ
where
    CopyField: ValueGetter<__Context__, Symbol!("z"), Value = f64>,
{
    fn len(__context__: &__Context__) -> f64 {
        let z: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("z"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        z
    }
}
impl<__Context__> IsProviderFor<LenCalculatorComponent, __Context__, ()> for LenFromZ
where
    CopyField: ValueGetter<__Context__, Symbol!("z"), Value = f64>,
{}
///Provider `LenFromZ` for [`LenCalculator`].
pub struct LenFromZ;
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl HasField<Symbol!("x")> for Point {
    type Value = f64;
    fn get_field(&self, key: ::core::marker::PhantomData<Symbol!("x")>) -> &Self::Value {
        &self.x
    }
}
impl HasFieldMut<Symbol!("x")> for Point {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("x")>,
    ) -> &mut Self::Value {
        &mut self.x
    }
}
impl HasField<Symbol!("y")> for Point {
    type Value = f64;
    fn get_field(&self, key: ::core::marker::PhantomData<Symbol!("y")>) -> &Self::Value {
        &self.y
    }
}
impl HasFieldMut<Symbol!("y")> for Point {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("y")>,
    ) -> &mut Self::Value {
        &mut self.y
    }
}
impl DelegateComponent<LenCalculatorComponent> for Point {
    type Delegate = LenFromZ;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LenCalculatorComponent, __Context__, __Params__> for Point
where
    LenFromZ: IsProviderFor<LenCalculatorComponent, __Context__, __Params__>,
{}
trait __CheckPoint<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckPoint<LenCalculatorComponent, ()> for Point {}
fn main() {}
