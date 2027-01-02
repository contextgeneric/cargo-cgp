#![feature(prelude_import)]
//! A getter on a *request* type resolves to the context's missing
//! wiring, not the opaque getter bound. The higher-order provider `RequireCredential`
//! reaches the context's credential type two ways: directly (`Self: HasCredentialType`, via
//! `#[uses]`) and through a getter on the request (`LoginRequest: HasCredential<Self>`,
//! whose `#[cgp_auto_getter]` blanket impl needs `App: HasCredentialType` because its return
//! type names `App::Credential`). Leaving `CredentialTypeProviderComponent` unwired is the
//! single mistake. The resolver descends the getter's blanket impl into its context-side
//! dependency, so the getter branch bottoms out on the same missing wiring as the direct
//! branch and the two collapse to one root cause under a `CGP-E001` header, rather than the
//! getter branch stopping at the bare foreign bound `LoginRequest: HasCredential<App>` and
//! reporting it as a second, misleading root cause (and leaking it as the header).
//!
//! The provider's two dependencies both reach the one missing wiring, so the graph renders them
//! converging on it, the second marked `(*)`.
//!
//! An authentication provider produces this shape: a getter bound on the request beside the real
//! missing credential-type wiring.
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
pub trait HasCredential<App>
where
    App: HasCredentialType,
{
    fn credential(&self) -> &Option<App::Credential>;
}
impl<__Context__, App> HasCredential<App> for __Context__
where
    App: HasCredentialType,
    __Context__: HasField<Symbol!("credential"), Value = Option<App::Credential>>,
{
    fn credential(&self) -> &Option<App::Credential> {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("credential")>)
    }
}
pub trait CanAuthenticate<Request> {
    fn authenticate(&self, request: Request) -> bool;
}
impl<__Context__, Request> CanAuthenticate<Request> for __Context__
where
    __Context__: Authenticator<__Context__, Request>,
{
    fn authenticate(&self, request: Request) -> bool {
        <__Context__ as Authenticator<__Context__, Request>>::authenticate(self, request)
    }
}
///Provider trait for [`CanAuthenticate`]. A provider imports this trait's component key, [`AuthenticatorComponent`], beside it.
pub trait Authenticator<
    __Context__,
    Request,
>: IsProviderFor<AuthenticatorComponent, __Context__, (Request)> {
    fn authenticate(__context__: &__Context__, request: Request) -> bool;
}
impl<__Provider__, __Context__, Request> Authenticator<__Context__, Request>
for __Provider__
where
    __Provider__: DelegateComponent<AuthenticatorComponent>
        + IsProviderFor<AuthenticatorComponent, __Context__, (Request)>,
    <__Provider__ as DelegateComponent<
        AuthenticatorComponent,
    >>::Delegate: Authenticator<__Context__, Request>,
{
    fn authenticate(__context__: &__Context__, request: Request) -> bool {
        <<__Provider__ as DelegateComponent<
            AuthenticatorComponent,
        >>::Delegate as Authenticator<
            __Context__,
            Request,
        >>::authenticate(__context__, request)
    }
}
///Component marker for [`CanAuthenticate`].
pub struct AuthenticatorComponent;
impl<__Context__, Request> Authenticator<__Context__, Request> for UseContext
where
    __Context__: CanAuthenticate<Request>,
{
    fn authenticate(__context__: &__Context__, request: Request) -> bool {
        <__Context__ as CanAuthenticate<Request>>::authenticate(__context__, request)
    }
}
impl<__Context__, Request> IsProviderFor<AuthenticatorComponent, __Context__, (Request)>
for UseContext
where
    __Context__: CanAuthenticate<Request>,
{}
impl<__Context__, Request, __Components__, __Path__> Authenticator<__Context__, Request>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: Authenticator<__Context__, Request>,
{
    fn authenticate(__context__: &__Context__, request: Request) -> bool {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Request)>>::Output,
        >>::Delegate as Authenticator<
            __Context__,
            Request,
        >>::authenticate(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    __Components__,
    __Path__,
> IsProviderFor<AuthenticatorComponent, __Context__, (Request)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: IsProviderFor<AuthenticatorComponent, __Context__, (Request)>
        + Authenticator<__Context__, Request>,
{}
impl<__Context__, Request> Authenticator<__Context__, Request> for AcceptAll {
    fn authenticate(__context__: &__Context__, _request: Request) -> bool {
        true
    }
}
impl<__Context__, Request> IsProviderFor<AuthenticatorComponent, __Context__, (Request)>
for AcceptAll {}
///Provider `AcceptAll` for [`Authenticator`].
pub struct AcceptAll;
impl<__Context__, Request, InAuth> Authenticator<__Context__, Request>
for RequireCredential<InAuth>
where
    Request: HasCredential<__Context__>,
    __Context__: HasCredentialType,
    InAuth: Authenticator<__Context__, Request>,
{
    fn authenticate(__context__: &__Context__, request: Request) -> bool {
        if request.credential().is_none() {
            return false;
        }
        InAuth::authenticate(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    InAuth,
> IsProviderFor<AuthenticatorComponent, __Context__, (Request)>
for RequireCredential<InAuth>
where
    Request: HasCredential<__Context__>,
    __Context__: HasCredentialType,
    InAuth: IsProviderFor<AuthenticatorComponent, __Context__, (Request)>
        + Authenticator<__Context__, Request>,
{}
///Provider `RequireCredential` for [`Authenticator`].
pub struct RequireCredential<InAuth>(pub ::core::marker::PhantomData<InAuth>);
pub struct LoginRequest {
    pub credential: Option<String>,
}
impl HasField<Symbol!("credential")> for LoginRequest {
    type Value = Option<String>;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("credential")>,
    ) -> &Self::Value {
        &self.credential
    }
}
impl HasFieldMut<Symbol!("credential")> for LoginRequest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("credential")>,
    ) -> &mut Self::Value {
        &mut self.credential
    }
}
pub struct App;
impl DelegateComponent<AuthenticatorComponent> for App {
    type Delegate = RequireCredential<AcceptAll>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AuthenticatorComponent, __Context__, __Params__> for App
where
    RequireCredential<
        AcceptAll,
    >: IsProviderFor<AuthenticatorComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<AuthenticatorComponent, LoginRequest> for App {}
fn main() {}
