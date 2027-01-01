#![feature(prelude_import)]
//! A getter on a request that returns an abstract type of the context, where the request lacks the
//! field.
//!
//! `App` gives the type `Credential`, so the field that `Login` lacks is the one cause there.
//! `Bare` does not wire the type, which is a second mistake, and the block for it names both.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasCredentialType {
    type Credential;
}
impl<__Context__> HasCredentialType for __Context__
where
    __Context__: CredentialTypeProvider<__Context__>,
{
    type Credential = <__Context__ as CredentialTypeProvider<__Context__>>::Credential;
}
///Provider trait for [`HasCredentialType`]. A provider imports this trait's component key, [`CredentialTypeProviderComponent`], beside it.
pub trait CredentialTypeProvider<
    __Context__,
>: IsProviderFor<CredentialTypeProviderComponent, __Context__, ()> {
    type Credential;
}
impl<__Provider__, __Context__> CredentialTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CredentialTypeProviderComponent>
        + IsProviderFor<CredentialTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CredentialTypeProviderComponent,
    >>::Delegate: CredentialTypeProvider<__Context__>,
{
    type Credential = <<__Provider__ as DelegateComponent<
        CredentialTypeProviderComponent,
    >>::Delegate as CredentialTypeProvider<__Context__>>::Credential;
}
mod __has_credential_type {
    ///Component marker for [`HasCredentialType`](super::HasCredentialType).
    pub struct CredentialTypeProviderComponent;
    ///The short name of the key of [`HasCredentialType`](super::HasCredentialType), for a `type` statement.
    pub mod credential_type_provider {
        ///The short name of [`CredentialTypeProviderComponent`](super::CredentialTypeProviderComponent), for a `type` statement.
        pub type Credential = super::CredentialTypeProviderComponent;
    }
}
pub use __has_credential_type::CredentialTypeProviderComponent;
pub use __has_credential_type::credential_type_provider;
impl IsTypeComponent for credential_type_provider::Credential {}
impl<__Context__> CredentialTypeProvider<__Context__> for UseContext
where
    __Context__: HasCredentialType,
{
    type Credential = <__Context__ as HasCredentialType>::Credential;
}
impl<__Context__> IsProviderFor<CredentialTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasCredentialType,
{}
impl<__Context__, __Components__, __Path__> CredentialTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: CredentialTypeProvider<__Context__>,
{
    type Credential = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as CredentialTypeProvider<__Context__>>::Credential;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CredentialTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CredentialTypeProviderComponent, __Context__, ()>
        + CredentialTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> CredentialTypeProvider<__Context__> for UseType<__Type__> {
    type Credential = __Type__;
}
impl<
    __Type__,
    __Context__,
> IsProviderFor<CredentialTypeProviderComponent, __Context__, ()> for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> CredentialTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        CredentialTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Credential = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<CredentialTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        CredentialTypeProviderComponent,
        Type = __Type__,
    >,
{}
pub trait HasCredential<Context>
where
    Context: HasCredentialType,
{
    fn credential(&self) -> &Context::Credential;
}
impl<__Context__, Context> HasCredential<Context> for __Context__
where
    Context: HasCredentialType,
    __Context__: HasField<Symbol!("credential"), Value = Context::Credential>,
{
    fn credential(&self) -> &Context::Credential {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("credential")>)
    }
}
pub trait CanHandle<Request> {
    fn handle(&self, request: &Request);
}
impl<__Context__, Request> CanHandle<Request> for __Context__
where
    __Context__: RequestHandler<__Context__, Request>,
{
    fn handle(&self, request: &Request) {
        <__Context__ as RequestHandler<__Context__, Request>>::handle(self, request)
    }
}
///Provider trait for [`CanHandle`]. A provider imports this trait's component key, [`RequestHandlerComponent`], beside it.
pub trait RequestHandler<
    __Context__,
    Request,
>: IsProviderFor<RequestHandlerComponent, __Context__, (Request)> {
    fn handle(__context__: &__Context__, request: &Request);
}
impl<__Provider__, __Context__, Request> RequestHandler<__Context__, Request>
for __Provider__
where
    __Provider__: DelegateComponent<RequestHandlerComponent>
        + IsProviderFor<RequestHandlerComponent, __Context__, (Request)>,
    <__Provider__ as DelegateComponent<
        RequestHandlerComponent,
    >>::Delegate: RequestHandler<__Context__, Request>,
{
    fn handle(__context__: &__Context__, request: &Request) {
        <<__Provider__ as DelegateComponent<
            RequestHandlerComponent,
        >>::Delegate as RequestHandler<
            __Context__,
            Request,
        >>::handle(__context__, request)
    }
}
///Component marker for [`CanHandle`].
pub struct RequestHandlerComponent;
impl<__Context__, Request> RequestHandler<__Context__, Request> for UseContext
where
    __Context__: CanHandle<Request>,
{
    fn handle(__context__: &__Context__, request: &Request) {
        <__Context__ as CanHandle<Request>>::handle(__context__, request)
    }
}
impl<__Context__, Request> IsProviderFor<RequestHandlerComponent, __Context__, (Request)>
for UseContext
where
    __Context__: CanHandle<Request>,
{}
impl<__Context__, Request, __Components__, __Path__> RequestHandler<__Context__, Request>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: RequestHandler<__Context__, Request>,
{
    fn handle(__context__: &__Context__, request: &Request) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Request)>>::Output,
        >>::Delegate as RequestHandler<
            __Context__,
            Request,
        >>::handle(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    __Components__,
    __Path__,
> IsProviderFor<RequestHandlerComponent, __Context__, (Request)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: IsProviderFor<RequestHandlerComponent, __Context__, (Request)>
        + RequestHandler<__Context__, Request>,
{}
impl<
    __Context__,
    Request: HasCredential<__Context__>,
> RequestHandler<__Context__, Request> for HandleWithCredential
where
    __Context__: HasCredentialType,
{
    fn handle(__context__: &__Context__, request: &Request) {
        let _ = request.credential();
    }
}
impl<
    __Context__,
    Request: HasCredential<__Context__>,
> IsProviderFor<RequestHandlerComponent, __Context__, (Request)> for HandleWithCredential
where
    __Context__: HasCredentialType,
{}
///Provider `HandleWithCredential` for [`RequestHandler`].
pub struct HandleWithCredential;
pub struct Login {
    pub user: String,
}
impl HasField<Symbol!("user")> for Login {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("user")>,
    ) -> &Self::Value {
        &self.user
    }
}
impl HasFieldMut<Symbol!("user")> for Login {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("user")>,
    ) -> &mut Self::Value {
        &mut self.user
    }
}
pub struct Logout {
    pub session: u64,
}
impl HasField<Symbol!("session")> for Logout {
    type Value = u64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("session")>,
    ) -> &Self::Value {
        &self.session
    }
}
impl HasFieldMut<Symbol!("session")> for Logout {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("session")>,
    ) -> &mut Self::Value {
        &mut self.session
    }
}
pub struct App;
impl DelegateComponent<CredentialTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CredentialTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<
        String,
    >: IsProviderFor<CredentialTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<RequestHandlerComponent> for App {
    type Delegate = HandleWithCredential;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for App
where
    HandleWithCredential: IsProviderFor<
        RequestHandlerComponent,
        __Context__,
        __Params__,
    >,
{}
pub struct Bare;
impl DelegateComponent<RequestHandlerComponent> for Bare {
    type Delegate = HandleWithCredential;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for Bare
where
    HandleWithCredential: IsProviderFor<
        RequestHandlerComponent,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestHandlerComponent, Login> for App {}
trait __CheckBare<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckBare<RequestHandlerComponent, Logout> for Bare {}
fn main() {}
