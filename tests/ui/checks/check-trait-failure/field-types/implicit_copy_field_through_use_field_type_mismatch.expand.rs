#![feature(prelude_import)]
//! A `CopyField` over `UseField` whose field's type is not the argument's.
//!
//! `#[implicit(CopyField<UseField<Symbol!("height_cm")>>)] height: f64` copies the `height_cm`
//! field, an `i32`. `CopyField`'s `ValueGetter::Value` therefore resolves to `i32` where `f64` is
//! required, an `E0271`. The argument's name is not the field's, so the tool names the mismatch on
//! the `Value` of `ValueGetter` on `CopyField<UseField<…>>`, under `[CGP-E005]`. `App` also has a
//! `height` field, which the getter does not read. The tool leaves it out, although the argument's
//! name gives it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::impls::{CopyField, UseField};
use cgp::prelude::*;
pub trait CanReadHeight {
    fn height(&self) -> f64;
}
impl<__Context__> CanReadHeight for __Context__
where
    __Context__: HeightReader<__Context__>,
{
    fn height(&self) -> f64 {
        <__Context__ as HeightReader<__Context__>>::height(self)
    }
}
///Provider trait for [`CanReadHeight`]. A provider imports this trait's component key, [`HeightReaderComponent`], beside it.
pub trait HeightReader<
    __Context__,
>: IsProviderFor<HeightReaderComponent, __Context__, ()> {
    fn height(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> HeightReader<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<HeightReaderComponent>
        + IsProviderFor<HeightReaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        HeightReaderComponent,
    >>::Delegate: HeightReader<__Context__>,
{
    fn height(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            HeightReaderComponent,
        >>::Delegate as HeightReader<__Context__>>::height(__context__)
    }
}
///Component marker for [`CanReadHeight`].
pub struct HeightReaderComponent;
impl<__Context__> HeightReader<__Context__> for UseContext
where
    __Context__: CanReadHeight,
{
    fn height(__context__: &__Context__) -> f64 {
        <__Context__ as CanReadHeight>::height(__context__)
    }
}
impl<__Context__> IsProviderFor<HeightReaderComponent, __Context__, ()> for UseContext
where
    __Context__: CanReadHeight,
{}
impl<__Context__, __Components__, __Path__> HeightReader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: HeightReader<__Context__>,
{
    fn height(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as HeightReader<__Context__>>::height(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<HeightReaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<HeightReaderComponent, __Context__, ()>
        + HeightReader<__Context__>,
{}
impl<__Context__> HeightReader<__Context__> for ReadHeightCm
where
    CopyField<
        UseField<Symbol!("height_cm")>,
    >: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{
    fn height(__context__: &__Context__) -> f64 {
        let height: f64 = <CopyField<
            UseField<Symbol!("height_cm")>,
        > as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        height
    }
}
impl<__Context__> IsProviderFor<HeightReaderComponent, __Context__, ()> for ReadHeightCm
where
    CopyField<
        UseField<Symbol!("height_cm")>,
    >: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{}
///Provider `ReadHeightCm` for [`HeightReader`].
pub struct ReadHeightCm;
pub struct App {
    pub height_cm: i32,
    pub height: u8,
}
impl HasField<Symbol!("height_cm")> for App {
    type Value = i32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("height_cm")>,
    ) -> &Self::Value {
        &self.height_cm
    }
}
impl HasFieldMut<Symbol!("height_cm")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("height_cm")>,
    ) -> &mut Self::Value {
        &mut self.height_cm
    }
}
impl HasField<Symbol!("height")> for App {
    type Value = u8;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &Self::Value {
        &self.height
    }
}
impl HasFieldMut<Symbol!("height")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &mut Self::Value {
        &mut self.height
    }
}
impl DelegateComponent<HeightReaderComponent> for App {
    type Delegate = ReadHeightCm;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HeightReaderComponent, __Context__, __Params__> for App
where
    ReadHeightCm: IsProviderFor<HeightReaderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<HeightReaderComponent, ()> for App {}
fn main() {}
