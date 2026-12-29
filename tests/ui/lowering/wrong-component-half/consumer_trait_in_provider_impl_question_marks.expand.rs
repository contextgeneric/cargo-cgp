#![feature(prelude_import)]
//! A `#[cgp_impl]` header naming the consumer trait, over a body with a wrong `?` of its own.
//!
//! Two rules drop errors here, and each may take only what follows from another mistake. The wrong
//! header gives errors on its trait, at the attribute, and on the method, which `[CGP-E032]` stands
//! for. `App` has no `name` field, so the call of `handle` fails, and rustc then reports the `?`
//! around the call twice, since its type is unknown.
//!
//! The other two errors are mistakes of their own and must show: the `?` on an `Option` inside the
//! argument of the failing call, and the `String` in place of a `u8`. Both stay once the header and
//! the field are fixed.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{CanHandle, Handler, HandlerComponent, PipeHandlers};
use cgp::prelude::*;
pub struct Prog<Steps>(pub PhantomData<Steps>);
impl<__Context__, Code, Input> Handler<__Context__, Code, Input> for HandleName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
    __Context__: HasErrorType,
{
    type Output = String;
    async fn handle(
        __context__: &__Context__,
        _tag: PhantomData<Code>,
        _input: Input,
    ) -> Result<String, <__Context__ as HasErrorType>::Error> {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        Ok(name.to_owned())
    }
}
impl<
    __Context__,
    Code,
    Input,
> IsProviderFor<HandlerComponent, __Context__, (Code, Input)> for HandleName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
    __Context__: HasErrorType,
{}
///Provider `HandleName` for [`Handler`].
pub struct HandleName;
///Wiring table for the `AppNamespace` namespace.
pub struct __AppNamespaceComponents;
///The `AppNamespace` namespace's wiring table.
pub trait AppNamespace<__Table__> {
    ///The provider table the `AppNamespace` namespace delegates to.
    type Delegate;
}
impl<__Table__, __Key__, __Value__> AppNamespace<__Table__> for __Key__
where
    __Key__: DefaultNamespace<__AppNamespaceComponents>,
    __Key__: DefaultNamespace<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<__Table__, __Wildcard__> AppNamespace<__Table__>
for PathCons<
    Symbol!("cgp"),
    PathCons<
        Symbol!("core"),
        PathCons<Symbol!("error"), PathCons<ErrorTypeProviderComponent, __Wildcard__>>,
    >,
> {
    type Delegate = UseType<String>;
}
impl<__Table__, Steps, __Wildcard__> AppNamespace<__Table__>
for PathCons<
    Symbol!("cgp"),
    PathCons<
        Symbol!("extra"),
        PathCons<
            Symbol!("handler"),
            PathCons<HandlerComponent, PathCons<Prog<Steps>, __Wildcard__>>,
        >,
    >,
> {
    type Delegate = PipeHandlers<Steps>;
}
pub struct App {
    pub port: String,
}
impl HasField<Symbol!("port")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: AppNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: AppNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
#[allow(async_fn_in_trait)]
pub trait CanVisit {
    async fn visit(&self, app: &App) -> Result<u8, String>;
}
#[allow(async_fn_in_trait)]
impl<__Context__> CanVisit for __Context__
where
    __Context__: Visitor<__Context__>,
{
    async fn visit(&self, app: &App) -> Result<u8, String> {
        <__Context__ as Visitor<__Context__>>::visit(self, app).await
    }
}
#[allow(async_fn_in_trait)]
///Provider trait for [`CanVisit`]. A provider imports this trait's component key, [`VisitorComponent`], beside it.
pub trait Visitor<__Context__>: IsProviderFor<VisitorComponent, __Context__, ()> {
    async fn visit(__context__: &__Context__, app: &App) -> Result<u8, String>;
}
#[allow(async_fn_in_trait)]
impl<__Provider__, __Context__> Visitor<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<VisitorComponent>
        + IsProviderFor<VisitorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        VisitorComponent,
    >>::Delegate: Visitor<__Context__>,
{
    async fn visit(__context__: &__Context__, app: &App) -> Result<u8, String> {
        <<__Provider__ as DelegateComponent<
            VisitorComponent,
        >>::Delegate as Visitor<__Context__>>::visit(__context__, app)
            .await
    }
}
///Component marker for [`CanVisit`].
pub struct VisitorComponent;
#[allow(async_fn_in_trait)]
impl<__Context__> Visitor<__Context__> for UseContext
where
    __Context__: CanVisit,
{
    async fn visit(__context__: &__Context__, app: &App) -> Result<u8, String> {
        <__Context__ as CanVisit>::visit(__context__, app).await
    }
}
impl<__Context__> IsProviderFor<VisitorComponent, __Context__, ()> for UseContext
where
    __Context__: CanVisit,
{}
#[allow(async_fn_in_trait)]
impl<__Context__, __Components__, __Path__> Visitor<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Visitor<__Context__>,
{
    async fn visit(__context__: &__Context__, app: &App) -> Result<u8, String> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Visitor<__Context__>>::visit(__context__, app)
            .await
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<VisitorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<VisitorComponent, __Context__, ()>
        + Visitor<__Context__>,
{}
fn find_input() -> Option<u8> {
    None
}
fn read_count() -> Result<String, String> {
    Err("no count".to_owned())
}
impl<__Context__> CanVisit<__Context__> for VisitApp {
    async fn visit(__context__: &__Context__, app: &App) -> Result<u8, String> {
        app.handle(PhantomData::<Prog<Product![HandleName]>>, find_input()?).await?;
        let count: u8 = read_count()?;
        Ok(count)
    }
}
impl<__Context__> IsProviderFor<CanVisitComponent, __Context__, ()> for VisitApp {}
///Provider `VisitApp` for [`CanVisit`].
pub struct VisitApp;
fn main() {}
