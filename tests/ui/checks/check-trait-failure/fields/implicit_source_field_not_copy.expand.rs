#![feature(prelude_import)]
//! A bare owned `#[implicit]` argument that copies a `String` field of another argument.
//!
//! `#[implicit(in request)] name: String` reads the field from `request` through `CopyField`,
//! whose `ValueGetter` impl requires the field's type to be `Copy`. The context `App` has a `name`
//! of its own, so a clone without the `in` would compile and read the wrong field. The help
//! therefore keeps the `in`, and leaves the name of the argument open, since the error has only
//! its type.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanReadRequest<Request> {
    fn user_name(&self, request: &Request) -> String;
}
impl<__Context__, Request> CanReadRequest<Request> for __Context__
where
    __Context__: RequestReader<__Context__, Request>,
{
    fn user_name(&self, request: &Request) -> String {
        <__Context__ as RequestReader<__Context__, Request>>::user_name(self, request)
    }
}
///Provider trait for [`CanReadRequest`]. A provider imports this trait's component key, [`RequestReaderComponent`], beside it.
pub trait RequestReader<
    __Context__,
    Request,
>: IsProviderFor<RequestReaderComponent, __Context__, (Request)> {
    fn user_name(__context__: &__Context__, request: &Request) -> String;
}
impl<__Provider__, __Context__, Request> RequestReader<__Context__, Request>
for __Provider__
where
    __Provider__: DelegateComponent<RequestReaderComponent>
        + IsProviderFor<RequestReaderComponent, __Context__, (Request)>,
    <__Provider__ as DelegateComponent<
        RequestReaderComponent,
    >>::Delegate: RequestReader<__Context__, Request>,
{
    fn user_name(__context__: &__Context__, request: &Request) -> String {
        <<__Provider__ as DelegateComponent<
            RequestReaderComponent,
        >>::Delegate as RequestReader<
            __Context__,
            Request,
        >>::user_name(__context__, request)
    }
}
///Component marker for [`CanReadRequest`].
pub struct RequestReaderComponent;
impl<__Context__, Request> RequestReader<__Context__, Request> for UseContext
where
    __Context__: CanReadRequest<Request>,
{
    fn user_name(__context__: &__Context__, request: &Request) -> String {
        <__Context__ as CanReadRequest<Request>>::user_name(__context__, request)
    }
}
impl<__Context__, Request> IsProviderFor<RequestReaderComponent, __Context__, (Request)>
for UseContext
where
    __Context__: CanReadRequest<Request>,
{}
impl<__Context__, Request, __Components__, __Path__> RequestReader<__Context__, Request>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: RequestReader<__Context__, Request>,
{
    fn user_name(__context__: &__Context__, request: &Request) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Request)>>::Output,
        >>::Delegate as RequestReader<
            __Context__,
            Request,
        >>::user_name(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    __Components__,
    __Path__,
> IsProviderFor<RequestReaderComponent, __Context__, (Request)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: IsProviderFor<RequestReaderComponent, __Context__, (Request)>
        + RequestReader<__Context__, Request>,
{}
impl<__Context__, Request> RequestReader<__Context__, Request> for ReadUserName
where
    CopyField: ValueGetter<Request, Symbol!("name"), Value = String>,
{
    fn user_name(__context__: &__Context__, request: &Request) -> String {
        let name: String = <CopyField as ValueGetter<
            Request,
            Symbol!("name"),
        >>::get_value(request, ::core::marker::PhantomData);
        name
    }
}
impl<__Context__, Request> IsProviderFor<RequestReaderComponent, __Context__, (Request)>
for ReadUserName
where
    CopyField: ValueGetter<Request, Symbol!("name"), Value = String>,
{}
///Provider `ReadUserName` for [`RequestReader`].
pub struct ReadUserName;
pub struct LoginRequest {
    pub name: String,
}
impl HasField<Symbol!("name")> for LoginRequest {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for LoginRequest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub struct App {
    pub name: String,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl DelegateComponent<RequestReaderComponent> for App {
    type Delegate = ReadUserName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestReaderComponent, __Context__, __Params__> for App
where
    ReadUserName: IsProviderFor<RequestReaderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestReaderComponent, LoginRequest> for App {}
fn main() {}
