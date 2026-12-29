#![feature(prelude_import)]
//! A provider that needs a getter on its argument's type, which is no context.
//!
//! `Login` lacks the field `user`, and `Logout` has one of another type. The getter `HasUser` is
//! implemented by a macro, so its bound alone does not lead to the field. Each check should name
//! the field on the request.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasUser {
    fn user(&self) -> &String;
}
impl<__Context__> HasUser for __Context__
where
    __Context__: HasField<Symbol!("user"), Value = String>,
{
    fn user(&self) -> &String {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("user")>)
    }
}
pub trait CanHandle<Request> {
    fn handle(&self, request: &Request) -> String;
}
impl<__Context__, Request> CanHandle<Request> for __Context__
where
    __Context__: RequestHandler<__Context__, Request>,
{
    fn handle(&self, request: &Request) -> String {
        <__Context__ as RequestHandler<__Context__, Request>>::handle(self, request)
    }
}
///Provider trait for [`CanHandle`]. A provider imports this trait's component key, [`RequestHandlerComponent`], beside it.
pub trait RequestHandler<
    __Context__,
    Request,
>: IsProviderFor<RequestHandlerComponent, __Context__, (Request)> {
    fn handle(__context__: &__Context__, request: &Request) -> String;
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
    fn handle(__context__: &__Context__, request: &Request) -> String {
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
    fn handle(__context__: &__Context__, request: &Request) -> String {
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
    fn handle(__context__: &__Context__, request: &Request) -> String {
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
impl<__Context__, Request: HasUser> RequestHandler<__Context__, Request>
for HandleForUser {
    fn handle(__context__: &__Context__, request: &Request) -> String {
        request.user().clone()
    }
}
impl<
    __Context__,
    Request: HasUser,
> IsProviderFor<RequestHandlerComponent, __Context__, (Request)> for HandleForUser {}
///Provider `HandleForUser` for [`RequestHandler`].
pub struct HandleForUser;
pub struct Login {
    pub password: String,
}
impl HasField<Symbol!("password")> for Login {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("password")>,
    ) -> &Self::Value {
        &self.password
    }
}
impl HasFieldMut<Symbol!("password")> for Login {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("password")>,
    ) -> &mut Self::Value {
        &mut self.password
    }
}
pub struct Logout {
    pub user: u64,
}
impl HasField<Symbol!("user")> for Logout {
    type Value = u64;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("user")>,
    ) -> &Self::Value {
        &self.user
    }
}
impl HasFieldMut<Symbol!("user")> for Logout {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("user")>,
    ) -> &mut Self::Value {
        &mut self.user
    }
}
pub struct App;
impl DelegateComponent<RequestHandlerComponent> for App {
    type Delegate = HandleForUser;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for App
where
    HandleForUser: IsProviderFor<RequestHandlerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestHandlerComponent, Login> for App {}
impl __CheckApp<RequestHandlerComponent, Logout> for App {}
fn main() {}
