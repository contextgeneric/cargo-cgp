#![feature(prelude_import)]
//! A missing field at the second link of a chain of `#[implicit]` sources.
//!
//! `host` is read from the argument `request`, and `name` from `host`. `WebRequest` has the field
//! `host`, and its type `Host` lacks `name`. The bound of each link is on the type of its own
//! source, so the tool leads with `[CGP-E110]`: the field is missing on `Host`, neither on the
//! request nor on the context `App`, which has a `name`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanReadHost<Request> {
    fn host_name(&self, request: &Request) -> String;
}
impl<__Context__, Request> CanReadHost<Request> for __Context__
where
    __Context__: HostReader<__Context__, Request>,
{
    fn host_name(&self, request: &Request) -> String {
        <__Context__ as HostReader<__Context__, Request>>::host_name(self, request)
    }
}
///Provider trait for [`CanReadHost`]. A provider imports this trait's component key, [`HostReaderComponent`], beside it.
pub trait HostReader<
    __Context__,
    Request,
>: IsProviderFor<HostReaderComponent, __Context__, (Request)> {
    fn host_name(__context__: &__Context__, request: &Request) -> String;
}
impl<__Provider__, __Context__, Request> HostReader<__Context__, Request>
for __Provider__
where
    __Provider__: DelegateComponent<HostReaderComponent>
        + IsProviderFor<HostReaderComponent, __Context__, (Request)>,
    <__Provider__ as DelegateComponent<
        HostReaderComponent,
    >>::Delegate: HostReader<__Context__, Request>,
{
    fn host_name(__context__: &__Context__, request: &Request) -> String {
        <<__Provider__ as DelegateComponent<
            HostReaderComponent,
        >>::Delegate as HostReader<
            __Context__,
            Request,
        >>::host_name(__context__, request)
    }
}
///Component marker for [`CanReadHost`].
pub struct HostReaderComponent;
impl<__Context__, Request> HostReader<__Context__, Request> for UseContext
where
    __Context__: CanReadHost<Request>,
{
    fn host_name(__context__: &__Context__, request: &Request) -> String {
        <__Context__ as CanReadHost<Request>>::host_name(__context__, request)
    }
}
impl<__Context__, Request> IsProviderFor<HostReaderComponent, __Context__, (Request)>
for UseContext
where
    __Context__: CanReadHost<Request>,
{}
impl<__Context__, Request, __Components__, __Path__> HostReader<__Context__, Request>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: HostReader<__Context__, Request>,
{
    fn host_name(__context__: &__Context__, request: &Request) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Request)>>::Output,
        >>::Delegate as HostReader<
            __Context__,
            Request,
        >>::host_name(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    __Components__,
    __Path__,
> IsProviderFor<HostReaderComponent, __Context__, (Request)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: IsProviderFor<HostReaderComponent, __Context__, (Request)>
        + HostReader<__Context__, Request>,
{}
impl<__Context__, Request, Host> HostReader<__Context__, Request> for ReadHostName
where
    Request: HasHost<Host = Host>,
    Request: HasField<Symbol!("host"), Value = Host>,
    Host: HasField<Symbol!("name"), Value = String>,
{
    fn host_name(__context__: &__Context__, request: &Request) -> String {
        let host: &Host = HasField::get_field(
            request,
            ::core::marker::PhantomData::<Symbol!("host")>,
        );
        let name: &String = HasField::get_field(
            host,
            ::core::marker::PhantomData::<Symbol!("name")>,
        );
        name.clone()
    }
}
impl<
    __Context__,
    Request,
    Host,
> IsProviderFor<HostReaderComponent, __Context__, (Request)> for ReadHostName
where
    Request: HasHost<Host = Host>,
    Request: HasField<Symbol!("host"), Value = Host>,
    Host: HasField<Symbol!("name"), Value = String>,
{}
///Provider `ReadHostName` for [`HostReader`].
pub struct ReadHostName;
pub trait HasHost {
    type Host;
}
pub struct Host {
    pub port: u16,
}
impl HasField<Symbol!("port")> for Host {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for Host {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
    }
}
pub struct WebRequest {
    pub host: Host,
}
impl HasField<Symbol!("host")> for WebRequest {
    type Value = Host;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &Self::Value {
        &self.host
    }
}
impl HasFieldMut<Symbol!("host")> for WebRequest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &mut Self::Value {
        &mut self.host
    }
}
impl HasHost for WebRequest {
    type Host = Host;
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
impl DelegateComponent<HostReaderComponent> for App {
    type Delegate = ReadHostName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HostReaderComponent, __Context__, __Params__> for App
where
    ReadHostName: IsProviderFor<HostReaderComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<HostReaderComponent, WebRequest> for App {}
fn main() {}
