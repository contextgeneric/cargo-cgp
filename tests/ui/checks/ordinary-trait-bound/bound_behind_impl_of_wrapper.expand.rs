#![feature(prelude_import)]
//! A bound on a wrapper type whose impl of the trait needs a trait of what the wrapper holds.
//!
//! The provider asks for `Json<Receipt>: IntoResponse`. The impl for `Json<Body>` needs
//! `Body: Serialize`, which `Receipt` does not implement. The message ends at the bound of the
//! provider, although an impl is there for it, and loses rustc's cause, `Receipt: Serialize`.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Serialize {
    fn serialize(&self) -> String;
}
pub trait IntoResponse {
    fn into_response(self) -> String;
}
pub struct Json<Body>(pub Body);
impl<Body: Serialize> IntoResponse for Json<Body> {
    fn into_response(self) -> String {
        self.0.serialize()
    }
}
pub trait CanHandle {
    fn handle(&self) -> String;
}
impl<__Context__> CanHandle for __Context__
where
    __Context__: RequestHandler<__Context__>,
{
    fn handle(&self) -> String {
        <__Context__ as RequestHandler<__Context__>>::handle(self)
    }
}
///Provider trait for [`CanHandle`]. A provider imports this trait's component key, [`RequestHandlerComponent`], beside it.
pub trait RequestHandler<
    __Context__,
>: IsProviderFor<RequestHandlerComponent, __Context__, ()> {
    fn handle(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> RequestHandler<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RequestHandlerComponent>
        + IsProviderFor<RequestHandlerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        RequestHandlerComponent,
    >>::Delegate: RequestHandler<__Context__>,
{
    fn handle(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            RequestHandlerComponent,
        >>::Delegate as RequestHandler<__Context__>>::handle(__context__)
    }
}
///Component marker for [`CanHandle`].
pub struct RequestHandlerComponent;
impl<__Context__> RequestHandler<__Context__> for UseContext
where
    __Context__: CanHandle,
{
    fn handle(__context__: &__Context__) -> String {
        <__Context__ as CanHandle>::handle(__context__)
    }
}
impl<__Context__> IsProviderFor<RequestHandlerComponent, __Context__, ()> for UseContext
where
    __Context__: CanHandle,
{}
impl<__Context__, __Components__, __Path__> RequestHandler<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: RequestHandler<__Context__>,
{
    fn handle(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as RequestHandler<__Context__>>::handle(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RequestHandlerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RequestHandlerComponent, __Context__, ()>
        + RequestHandler<__Context__>,
{}
impl<__Context__, Body: Default> RequestHandler<__Context__> for RespondWith<Body>
where
    Json<Body>: IntoResponse,
{
    fn handle(__context__: &__Context__) -> String {
        Json(Body::default()).into_response()
    }
}
impl<__Context__, Body: Default> IsProviderFor<RequestHandlerComponent, __Context__, ()>
for RespondWith<Body>
where
    Json<Body>: IntoResponse,
{}
///Provider `RespondWith` for [`RequestHandler`].
pub struct RespondWith<Body>(pub ::core::marker::PhantomData<Body>);
pub struct Receipt;
#[automatically_derived]
impl ::core::default::Default for Receipt {
    #[inline]
    fn default() -> Self {
        Receipt {}
    }
}
pub struct App;
impl DelegateComponent<RequestHandlerComponent> for App {
    type Delegate = RespondWith<Receipt>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for App
where
    RespondWith<
        Receipt,
    >: IsProviderFor<RequestHandlerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestHandlerComponent, ()> for App {}
fn main() {}
