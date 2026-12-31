#![feature(prelude_import)]
//! A generic wrapper that gives its fields by `Deref`, on which a provider reads a field and a
//! position as another type.
//!
//! `Shared<Size>` dereferences to `Size`, and `Shared<Pair>` to `Pair`, by one impl for every `T`.
//! `ReadHeight` reads `height` as an `f64`, and `ReadFirst` requires the field `Index<0>` as one.
//! Both are an `i32`. The tool follows no generic impl of `Deref`, so it names each field on the
//! wrapper, with the type that the wrapper gives.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::ops::Deref;
use cgp::core::field::traits::HasField;
use cgp::core::field::types::Index;
use cgp::prelude::*;
pub trait CanReadLength {
    fn read_length(&self) -> f64;
}
impl<__Context__> CanReadLength for __Context__
where
    __Context__: LengthReader<__Context__>,
{
    fn read_length(&self) -> f64 {
        <__Context__ as LengthReader<__Context__>>::read_length(self)
    }
}
///Provider trait for [`CanReadLength`]. A provider imports this trait's component key, [`LengthReaderComponent`], beside it.
pub trait LengthReader<
    __Context__,
>: IsProviderFor<LengthReaderComponent, __Context__, ()> {
    fn read_length(__context__: &__Context__) -> f64;
}
impl<__Provider__, __Context__> LengthReader<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LengthReaderComponent>
        + IsProviderFor<LengthReaderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LengthReaderComponent,
    >>::Delegate: LengthReader<__Context__>,
{
    fn read_length(__context__: &__Context__) -> f64 {
        <<__Provider__ as DelegateComponent<
            LengthReaderComponent,
        >>::Delegate as LengthReader<__Context__>>::read_length(__context__)
    }
}
///Component marker for [`CanReadLength`].
pub struct LengthReaderComponent;
impl<__Context__> LengthReader<__Context__> for UseContext
where
    __Context__: CanReadLength,
{
    fn read_length(__context__: &__Context__) -> f64 {
        <__Context__ as CanReadLength>::read_length(__context__)
    }
}
impl<__Context__> IsProviderFor<LengthReaderComponent, __Context__, ()> for UseContext
where
    __Context__: CanReadLength,
{}
impl<__Context__, __Components__, __Path__> LengthReader<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: LengthReader<__Context__>,
{
    fn read_length(__context__: &__Context__) -> f64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as LengthReader<__Context__>>::read_length(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LengthReaderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LengthReaderComponent, __Context__, ()>
        + LengthReader<__Context__>,
{}
impl<__Context__> LengthReader<__Context__> for ReadHeight
where
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{
    fn read_length(__context__: &__Context__) -> f64 {
        let height: f64 = <CopyField as ValueGetter<
            __Context__,
            Symbol!("height"),
        >>::get_value(__context__, ::core::marker::PhantomData);
        height
    }
}
impl<__Context__> IsProviderFor<LengthReaderComponent, __Context__, ()> for ReadHeight
where
    CopyField: ValueGetter<__Context__, Symbol!("height"), Value = f64>,
{}
///Provider `ReadHeight` for [`LengthReader`].
pub struct ReadHeight;
impl<__Context__> LengthReader<__Context__> for ReadFirst
where
    __Context__: HasField<Index<0>, Value = f64>,
{
    fn read_length(__context__: &__Context__) -> f64 {
        *__context__.get_field(core::marker::PhantomData)
    }
}
impl<__Context__> IsProviderFor<LengthReaderComponent, __Context__, ()> for ReadFirst
where
    __Context__: HasField<Index<0>, Value = f64>,
{}
///Provider `ReadFirst` for [`LengthReader`].
pub struct ReadFirst;
pub struct Size {
    pub height: i32,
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
pub struct Pair(pub i32, pub i32);
impl HasField<Index<0>> for Pair {
    type Value = i32;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl HasFieldMut<Index<0>> for Pair {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<0>>,
    ) -> &mut Self::Value {
        &mut self.0
    }
}
impl HasField<Index<1>> for Pair {
    type Value = i32;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<1>>) -> &Self::Value {
        &self.1
    }
}
impl HasFieldMut<Index<1>> for Pair {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<1>>,
    ) -> &mut Self::Value {
        &mut self.1
    }
}
pub struct Shared<T> {
    pub inner: T,
}
impl<T> Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner
    }
}
impl DelegateComponent<LengthReaderComponent> for Shared<Size> {
    type Delegate = ReadHeight;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LengthReaderComponent, __Context__, __Params__> for Shared<Size>
where
    ReadHeight: IsProviderFor<LengthReaderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<LengthReaderComponent> for Shared<Pair> {
    type Delegate = ReadFirst;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<LengthReaderComponent, __Context__, __Params__> for Shared<Pair>
where
    ReadFirst: IsProviderFor<LengthReaderComponent, __Context__, __Params__>,
{}
trait CheckSize<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckSize<LengthReaderComponent, ()> for Shared<Size> {}
trait CheckPair<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl CheckPair<LengthReaderComponent, ()> for Shared<Pair> {}
fn main() {}
