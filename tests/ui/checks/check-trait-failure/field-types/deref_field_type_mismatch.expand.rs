#![feature(prelude_import)]
//! A context that gives its fields by `Deref`, two of which have another type than a provider
//! reads.
//!
//! `Rectangle` dereferences to `Size`, which declares `height` and `width` as an `i32`.
//! `ReadHeight` reads the first by value as an `f64`, and `ReadWidth` the second by reference. The
//! tool names both fields on `Size`, which gives them. `Rectangle` declares a `width` of its own, a
//! `u8` that nothing reads, so the message on `width` does not name it.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::ops::Deref;
use cgp::prelude::*;
pub trait CanReadHeight {
    fn read_height(&self) -> f64;
}
impl<__Context__> CanReadHeight for __Context__
where
    __Context__: HeightReader<__Context__>,
{
    fn read_height(&self) -> f64 {
        <__Context__ as HeightReader<__Context__>>::read_height(self)
    }
}
///Provider trait for [`CanReadHeight`]. A provider imports this trait's component key, [`HeightReaderComponent`], beside it.
pub trait HeightReader<
    __Context__,
>: IsProviderFor<HeightReaderComponent, __Context__, ()> {
    fn read_height(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> HeightReader<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<HeightReaderComponent>
        + IsProviderFor<HeightReaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        HeightReaderComponent,
    >>::Delegate: HeightReader<__Context__>,
{
    fn read_height(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            HeightReaderComponent,
        >>::Delegate as HeightReader<__Context__>>::read_height(__context__)
    }
}
///Component marker for [`CanReadHeight`].
pub struct HeightReaderComponent;
impl<__Context__> HeightReader<__Context__> for UseContext
where
    __Context__: CanReadHeight,
{
    fn read_height(__context__: &__Context__) -> f64 {
        <__Context__ as CanReadHeight>::read_height(__context__)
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
    fn read_height(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as HeightReader<__Context__>>::read_height(__context__)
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
pub trait CanReadWidth {
    fn read_width(&self) -> f64;
}
impl<__Context__> CanReadWidth for __Context__
where
    __Context__: WidthReader<__Context__>,
{
    fn read_width(&self) -> f64 {
        <__Context__ as WidthReader<__Context__>>::read_width(self)
    }
}
///Provider trait for [`CanReadWidth`]. A provider imports this trait's component key, [`WidthReaderComponent`], beside it.
pub trait WidthReader<
    __Context__,
>: IsProviderFor<WidthReaderComponent, __Context__, ()> {
    fn read_width(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> WidthReader<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<WidthReaderComponent>
        + IsProviderFor<WidthReaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        WidthReaderComponent,
    >>::Delegate: WidthReader<__Context__>,
{
    fn read_width(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            WidthReaderComponent,
        >>::Delegate as WidthReader<__Context__>>::read_width(__context__)
    }
}
///Component marker for [`CanReadWidth`].
pub struct WidthReaderComponent;
impl<__Context__> WidthReader<__Context__> for UseContext
where
    __Context__: CanReadWidth,
{
    fn read_width(__context__: &__Context__) -> f64 {
        <__Context__ as CanReadWidth>::read_width(__context__)
    }
}
impl<__Context__> IsProviderFor<WidthReaderComponent, __Context__, ()> for UseContext
where
    __Context__: CanReadWidth,
{}
impl<__Context__, __Components__, __Path__> WidthReader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: WidthReader<__Context__>,
{
    fn read_width(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as WidthReader<__Context__>>::read_width(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<WidthReaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<WidthReaderComponent, __Context__, ()>
        + WidthReader<__Context__>,
{}
impl<__Context__> HeightReader<__Context__> for ReadHeight
where
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{
    fn read_height(__context__: &__Context__) -> f64 {
        let height: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        height
    }
}
impl<__Context__> IsProviderFor<HeightReaderComponent, __Context__, ()> for ReadHeight
where
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{}
///Provider `ReadHeight` for [`HeightReader`].
pub struct ReadHeight;
impl<__Context__> WidthReader<__Context__> for ReadWidth
where
    __Context__: HasField<Symbol!("width"), Value = f64>,
{
    fn read_width(__context__: &__Context__) -> f64 {
        let width: &f64 = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("width")>,
        );
        *width
    }
}
impl<__Context__> IsProviderFor<WidthReaderComponent, __Context__, ()> for ReadWidth
where
    __Context__: HasField<Symbol!("width"), Value = f64>,
{}
///Provider `ReadWidth` for [`WidthReader`].
pub struct ReadWidth;
pub struct Size {
    pub height: i32,
    pub width: i32,
}
impl HasField<Symbol!("height")> for Size {
    type Value = i32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &Self::Value {
        &self.height
    }
}
impl HasFieldMut<Symbol!("height")> for Size {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("height")>,
    ) -> &mut Self::Value {
        &mut self.height
    }
}
impl HasField<Symbol!("width")> for Size {
    type Value = i32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &Self::Value {
        &self.width
    }
}
impl HasFieldMut<Symbol!("width")> for Size {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("width")>,
    ) -> &mut Self::Value {
        &mut self.width
    }
}
pub struct Rectangle {
    pub size: Size,
    pub width: u8,
}
impl Deref for Rectangle {
    type Target = Size;
    fn deref(&self) -> &Size {
        &self.size
    }
}
impl DelegateComponent<HeightReaderComponent> for Rectangle {
    type Delegate = ReadHeight;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HeightReaderComponent, __Context__, __Params__> for Rectangle
where
    ReadHeight: IsProviderFor<HeightReaderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<WidthReaderComponent> for Rectangle {
    type Delegate = ReadWidth;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<WidthReaderComponent, __Context__, __Params__> for Rectangle
where
    ReadWidth: IsProviderFor<WidthReaderComponent, __Context__, __Params__>,
{}
trait __CheckRectangle<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRectangle<HeightReaderComponent, ()> for Rectangle {}
impl __CheckRectangle<WidthReaderComponent, ()> for Rectangle {}
fn main() {}
