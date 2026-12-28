#![feature(prelude_import)]
//! A field of the wrong type on the source of an `#[implicit]` argument.
//!
//! `#[implicit(in request)] quantity: &u64` reads the field from `request`, whose `quantity` is a
//! `u32`. The tool names the field on `TransferRequest`. The context `App` has a `quantity` of the
//! required type, which the argument does not read.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanReadQuantity<Request> {
    fn quantity(&self, request: &Request) -> u64;
}
impl<__Context__, Request> CanReadQuantity<Request> for __Context__
where
    __Context__: QuantityReader<__Context__, Request>,
{
    fn quantity(&self, request: &Request) -> u64 {
        <__Context__ as QuantityReader<__Context__, Request>>::quantity(self, request)
    }
}
///Provider trait for [`CanReadQuantity`]. A provider imports this trait's component key, [`QuantityReaderComponent`], beside it.
pub trait QuantityReader<
    __Context__,
    Request,
>: IsProviderFor<QuantityReaderComponent, __Context__, (Request)> {
    fn quantity(__context__: &__Context__, request: &Request) -> u64;
}
impl<__Provider__, __Context__, Request> QuantityReader<__Context__, Request>
for __Provider__
where
    __Provider__: DelegateComponent<QuantityReaderComponent>
        + IsProviderFor<QuantityReaderComponent, __Context__, (Request)>,
    <__Provider__ as DelegateComponent<
        QuantityReaderComponent,
    >>::Delegate: QuantityReader<__Context__, Request>,
{
    fn quantity(__context__: &__Context__, request: &Request) -> u64 {
        <<__Provider__ as DelegateComponent<
            QuantityReaderComponent,
        >>::Delegate as QuantityReader<
            __Context__,
            Request,
        >>::quantity(__context__, request)
    }
}
///Component marker for [`CanReadQuantity`].
pub struct QuantityReaderComponent;
impl<__Context__, Request> QuantityReader<__Context__, Request> for UseContext
where
    __Context__: CanReadQuantity<Request>,
{
    fn quantity(__context__: &__Context__, request: &Request) -> u64 {
        <__Context__ as CanReadQuantity<Request>>::quantity(__context__, request)
    }
}
impl<__Context__, Request> IsProviderFor<QuantityReaderComponent, __Context__, (Request)>
for UseContext
where
    __Context__: CanReadQuantity<Request>,
{}
impl<__Context__, Request, __Components__, __Path__> QuantityReader<__Context__, Request>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: QuantityReader<__Context__, Request>,
{
    fn quantity(__context__: &__Context__, request: &Request) -> u64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Request)>>::Output,
        >>::Delegate as QuantityReader<
            __Context__,
            Request,
        >>::quantity(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    __Components__,
    __Path__,
> IsProviderFor<QuantityReaderComponent, __Context__, (Request)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: IsProviderFor<QuantityReaderComponent, __Context__, (Request)>
        + QuantityReader<__Context__, Request>,
{}
impl<__Context__, Request> QuantityReader<__Context__, Request> for ReadQuantity
where
    Request: HasField<Symbol!("quantity"), Value = u64>,
{
    fn quantity(__context__: &__Context__, request: &Request) -> u64 {
        let quantity: &u64 = HasField::get_field(
            request,
            ::core::marker::PhantomData::<Symbol!("quantity")>,
        );
        *quantity
    }
}
impl<__Context__, Request> IsProviderFor<QuantityReaderComponent, __Context__, (Request)>
for ReadQuantity
where
    Request: HasField<Symbol!("quantity"), Value = u64>,
{}
///Provider `ReadQuantity` for [`QuantityReader`].
pub struct ReadQuantity;
pub struct TransferRequest {
    pub quantity: u32,
}
impl HasField<Symbol!("quantity")> for TransferRequest {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("quantity")>,
    ) -> &Self::Value {
        &self.quantity
    }
}
impl HasFieldMut<Symbol!("quantity")> for TransferRequest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("quantity")>,
    ) -> &mut Self::Value {
        &mut self.quantity
    }
}
pub struct App {
    pub quantity: u64,
}
impl HasField<Symbol!("quantity")> for App {
    type Value = u64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("quantity")>,
    ) -> &Self::Value {
        &self.quantity
    }
}
impl HasFieldMut<Symbol!("quantity")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("quantity")>,
    ) -> &mut Self::Value {
        &mut self.quantity
    }
}
impl DelegateComponent<QuantityReaderComponent> for App {
    type Delegate = ReadQuantity;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<QuantityReaderComponent, __Context__, __Params__> for App
where
    ReadQuantity: IsProviderFor<QuantityReaderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<QuantityReaderComponent, TransferRequest> for App {}
fn main() {}
