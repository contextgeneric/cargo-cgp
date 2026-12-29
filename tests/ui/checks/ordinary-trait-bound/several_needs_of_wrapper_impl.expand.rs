#![feature(prelude_import)]
//! An impl for a wrapper type with two needs that are not met: a trait and an associated type.
//!
//! The provider asks for `Rows<IntoIter<u16>, Receipt>: IntoResponse`. The impl for
//! `Rows<Items, Footer>` needs an iterator over `u8`, where the program has one over `u16`, and
//! `Footer: Serialize`, which `Receipt` does not implement. rustc names the first one alone. The
//! message names both, since each needs a fix of its own.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::vec::IntoIter;
use cgp::prelude::*;
pub trait Serialize {
    fn serialize(&self) -> String;
}
pub trait IntoResponse {
    fn into_response(self) -> String;
}
pub struct Rows<Items, Footer> {
    pub items: Items,
    pub footer: Footer,
}
impl<Items, Footer> IntoResponse for Rows<Items, Footer>
where
    Items: Iterator<Item = u8>,
    Footer: Serialize,
{
    fn into_response(self) -> String {
        let total: u32 = self.items.map(u32::from).sum();
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("{1} {0}", self.footer.serialize(), total))
        })
    }
}
pub trait CanHandle<Request> {
    fn handle(&self, request: Request) -> String;
}
impl<__Context__, Request> CanHandle<Request> for __Context__
where
    __Context__: RequestHandler<__Context__, Request>,
{
    fn handle(&self, request: Request) -> String {
        <__Context__ as RequestHandler<__Context__, Request>>::handle(self, request)
    }
}
///Provider trait for [`CanHandle`]. A provider imports this trait's component key, [`RequestHandlerComponent`], beside it.
pub trait RequestHandler<
    __Context__,
    Request,
>: IsProviderFor<RequestHandlerComponent, __Context__, (Request)> {
    fn handle(__context__: &__Context__, request: Request) -> String;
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
    fn handle(__context__: &__Context__, request: Request) -> String {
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
    fn handle(__context__: &__Context__, request: Request) -> String {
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
    fn handle(__context__: &__Context__, request: Request) -> String {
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
impl<__Context__, Request: IntoResponse> RequestHandler<__Context__, Request>
for RespondWithRequest {
    fn handle(__context__: &__Context__, request: Request) -> String {
        request.into_response()
    }
}
impl<
    __Context__,
    Request: IntoResponse,
> IsProviderFor<RequestHandlerComponent, __Context__, (Request)> for RespondWithRequest {}
///Provider `RespondWithRequest` for [`RequestHandler`].
pub struct RespondWithRequest;
pub struct Receipt;
pub struct App;
impl DelegateComponent<RequestHandlerComponent> for App {
    type Delegate = RespondWithRequest;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for App
where
    RespondWithRequest: IsProviderFor<RequestHandlerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestHandlerComponent, Rows<IntoIter<u16>, Receipt>> for App {}
fn main() {}
