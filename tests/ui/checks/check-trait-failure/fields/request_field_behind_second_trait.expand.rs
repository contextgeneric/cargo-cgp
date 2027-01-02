#![feature(prelude_import)]
//! Two needs of a request type behind blanket impls, which the walk does not follow there.
//!
//! `Login` lacks the field `user`, which `HasUser` reads. The provider asks for `HasOwner`, whose
//! impl for any type requires `HasUser` in turn. `Logout` has a field `user` of the type `u64`, and
//! the function `hello` reads it as a `&str`, which needs `u64: AsRef<str>`. The headlines name
//! these two needs in the compiler's words, and both chains end at the bound of the provider. So
//! nothing calls `user` a missing field of `Login`, or names the field of `Logout`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
pub trait HasOwner {
    fn owner(&self) -> String;
}
impl<Request: HasUser> HasOwner for Request {
    fn owner(&self) -> String {
        self.user().clone()
    }
}
///The trait for the `hello` operation.
pub trait Hello {
    ///The `hello` operation.
    fn hello(&self) -> String;
}
impl<__Context__> Hello for __Context__
where
    Self: HasField<Symbol!("user"), Value: ::core::convert::AsRef<str>>,
{
    fn hello(&self) -> String {
        let user: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("user")>),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Hello, {0}!", user))
        })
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
impl<__Context__, Request: HasOwner> RequestHandler<__Context__, Request>
for HandleForOwner {
    fn handle(__context__: &__Context__, request: &Request) -> String {
        request.owner()
    }
}
impl<
    __Context__,
    Request: HasOwner,
> IsProviderFor<RequestHandlerComponent, __Context__, (Request)> for HandleForOwner {}
///Provider `HandleForOwner` for [`RequestHandler`].
pub struct HandleForOwner;
impl<__Context__, Request: Hello> RequestHandler<__Context__, Request>
for HandleWithHello {
    fn handle(__context__: &__Context__, request: &Request) -> String {
        request.hello()
    }
}
impl<
    __Context__,
    Request: Hello,
> IsProviderFor<RequestHandlerComponent, __Context__, (Request)> for HandleWithHello {}
///Provider `HandleWithHello` for [`RequestHandler`].
pub struct HandleWithHello;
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
    type Delegate = RedirectLookup<App, Path!(@RequestHandlerComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@RequestHandlerComponent),
    >: IsProviderFor<RequestHandlerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<RequestHandlerComponent, PathCons<Login, __Wildcard__>>>
for App {
    type Delegate = HandleForOwner;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<RequestHandlerComponent, PathCons<Login, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    HandleForOwner: IsProviderFor<
        PathCons<RequestHandlerComponent, PathCons<Login, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<RequestHandlerComponent, PathCons<Logout, __Wildcard__>>>
for App {
    type Delegate = HandleWithHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<RequestHandlerComponent, PathCons<Logout, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    HandleWithHello: IsProviderFor<
        PathCons<RequestHandlerComponent, PathCons<Logout, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestHandlerComponent, Login> for App {}
impl __CheckApp<RequestHandlerComponent, Logout> for App {}
fn main() {}
