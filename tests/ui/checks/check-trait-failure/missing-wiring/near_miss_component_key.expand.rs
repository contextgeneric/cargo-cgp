#![feature(prelude_import)]
//! A context that wires a component whose name differs from the missing one's in its case alone.
//!
//! `App` wires `HTTPClientComponent`, the key of `CanSendHTTP`. Its check asks for
//! `HttpClientComponent`, the key of `CanSendHttp`. The tool reports the missing component. A help
//! names the similar key, before the one that wires the component.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanSendHttp {
    fn send_http(&self, url: &str) -> String;
}
impl<__Context__> CanSendHttp for __Context__
where
    __Context__: HttpClient<__Context__>,
{
    fn send_http(&self, url: &str) -> String {
        <__Context__ as HttpClient<__Context__>>::send_http(self, url)
    }
}
///Provider trait for [`CanSendHttp`]. A provider imports this trait's component key, [`HttpClientComponent`], beside it.
pub trait HttpClient<__Context__>: IsProviderFor<HttpClientComponent, __Context__, ()> {
    fn send_http(__context__: &__Context__, url: &str) -> String;
}
impl<__Provider__, __Context__> HttpClient<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<HttpClientComponent>
        + IsProviderFor<HttpClientComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        HttpClientComponent,
    >>::Delegate: HttpClient<__Context__>,
{
    fn send_http(__context__: &__Context__, url: &str) -> String {
        <<__Provider__ as DelegateComponent<
            HttpClientComponent,
        >>::Delegate as HttpClient<__Context__>>::send_http(__context__, url)
    }
}
///Component marker for [`CanSendHttp`].
pub struct HttpClientComponent;
impl<__Context__> HttpClient<__Context__> for UseContext
where
    __Context__: CanSendHttp,
{
    fn send_http(__context__: &__Context__, url: &str) -> String {
        <__Context__ as CanSendHttp>::send_http(__context__, url)
    }
}
impl<__Context__> IsProviderFor<HttpClientComponent, __Context__, ()> for UseContext
where
    __Context__: CanSendHttp,
{}
impl<__Context__, __Components__, __Path__> HttpClient<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: HttpClient<__Context__>,
{
    fn send_http(__context__: &__Context__, url: &str) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as HttpClient<__Context__>>::send_http(__context__, url)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<HttpClientComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<HttpClientComponent, __Context__, ()>
        + HttpClient<__Context__>,
{}
pub trait CanSendHTTP {
    fn send_legacy(&self, url: &str) -> String;
}
impl<__Context__> CanSendHTTP for __Context__
where
    __Context__: HTTPClient<__Context__>,
{
    fn send_legacy(&self, url: &str) -> String {
        <__Context__ as HTTPClient<__Context__>>::send_legacy(self, url)
    }
}
///Provider trait for [`CanSendHTTP`]. A provider imports this trait's component key, [`HTTPClientComponent`], beside it.
pub trait HTTPClient<__Context__>: IsProviderFor<HTTPClientComponent, __Context__, ()> {
    fn send_legacy(__context__: &__Context__, url: &str) -> String;
}
impl<__Provider__, __Context__> HTTPClient<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<HTTPClientComponent>
        + IsProviderFor<HTTPClientComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        HTTPClientComponent,
    >>::Delegate: HTTPClient<__Context__>,
{
    fn send_legacy(__context__: &__Context__, url: &str) -> String {
        <<__Provider__ as DelegateComponent<
            HTTPClientComponent,
        >>::Delegate as HTTPClient<__Context__>>::send_legacy(__context__, url)
    }
}
///Component marker for [`CanSendHTTP`].
pub struct HTTPClientComponent;
impl<__Context__> HTTPClient<__Context__> for UseContext
where
    __Context__: CanSendHTTP,
{
    fn send_legacy(__context__: &__Context__, url: &str) -> String {
        <__Context__ as CanSendHTTP>::send_legacy(__context__, url)
    }
}
impl<__Context__> IsProviderFor<HTTPClientComponent, __Context__, ()> for UseContext
where
    __Context__: CanSendHTTP,
{}
impl<__Context__, __Components__, __Path__> HTTPClient<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: HTTPClient<__Context__>,
{
    fn send_legacy(__context__: &__Context__, url: &str) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as HTTPClient<__Context__>>::send_legacy(__context__, url)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<HTTPClientComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<HTTPClientComponent, __Context__, ()>
        + HTTPClient<__Context__>,
{}
impl<__Context__> HTTPClient<__Context__> for EchoUrl {
    fn send_legacy(__context__: &__Context__, url: &str) -> String {
        url.to_owned()
    }
}
impl<__Context__> IsProviderFor<HTTPClientComponent, __Context__, ()> for EchoUrl {}
///Provider `EchoUrl` for [`HTTPClient`].
pub struct EchoUrl;
pub struct App;
impl DelegateComponent<HTTPClientComponent> for App {
    type Delegate = EchoUrl;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HTTPClientComponent, __Context__, __Params__> for App
where
    EchoUrl: IsProviderFor<HTTPClientComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<HttpClientComponent, ()> for App {}
fn main() {}
