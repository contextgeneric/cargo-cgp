#![feature(prelude_import)]
//! A field that the context lacks, behind two impls for types that hold the context.
//!
//! The provider asks for `Json<Page<App>>: IntoResponse`. The impl for `Json<Body>` needs
//! `Body: Serialize`, and the one for `Page<App>` needs the getter `HasTitle` of `App`, which lacks
//! the field `title`. The message ends at the bound of the provider, and does not name the field.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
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
pub trait HasTitle {
    fn title(&self) -> &str;
}
impl<__Context__> HasTitle for __Context__
where
    __Context__: HasField<Symbol!("title"), Value = String>,
{
    fn title(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("title")>),
        )
    }
}
pub struct Page<Context>(pub Context);
impl<Context: HasTitle> Serialize for Page<Context> {
    fn serialize(&self) -> String {
        self.0.title().to_owned()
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
impl<__Context__> RequestHandler<__Context__> for RespondWithPage
where
    __Context__: Clone,
    Json<Page<__Context__>>: IntoResponse,
{
    fn handle(__context__: &__Context__) -> String {
        Json(Page(__context__.clone())).into_response()
    }
}
impl<__Context__> IsProviderFor<RequestHandlerComponent, __Context__, ()>
for RespondWithPage
where
    __Context__: Clone,
    Json<Page<__Context__>>: IntoResponse,
{}
///Provider `RespondWithPage` for [`RequestHandler`].
pub struct RespondWithPage;
pub struct App {
    pub name: String,
}
#[automatically_derived]
impl ::core::clone::Clone for App {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        App {
            name: ::core::clone::Clone::clone(&self.name),
        }
    }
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
impl DelegateComponent<RequestHandlerComponent> for App {
    type Delegate = RespondWithPage;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestHandlerComponent, __Context__, __Params__> for App
where
    RespondWithPage: IsProviderFor<RequestHandlerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestHandlerComponent, ()> for App {}
fn main() {}
