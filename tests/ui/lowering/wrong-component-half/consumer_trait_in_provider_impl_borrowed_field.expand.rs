#![feature(prelude_import)]
//! A `#[cgp_impl]` header naming the consumer trait, beside a missing field that the provider
//! borrows.
//!
//! The program makes two mistakes. `impl CanConnect` should be `impl Connector`, and `App` lacks
//! the field `config`. The provider reads the field as `&Config`, so its impl requires that type.
//! The tool reports the header as `[CGP-E032]` and reads the requirements off the impl as written.
//! The `help` on the missing field therefore names the type too, as `config: Config`.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Config {
    pub url: String,
}
pub trait CanConnect {
    fn connect(&self) -> String;
}
impl<__Context__> CanConnect for __Context__
where
    __Context__: Connector<__Context__>,
{
    fn connect(&self) -> String {
        <__Context__ as Connector<__Context__>>::connect(self)
    }
}
///Provider trait for [`CanConnect`]. A provider imports this trait's component key, [`ConnectorComponent`], beside it.
pub trait Connector<__Context__>: IsProviderFor<ConnectorComponent, __Context__, ()> {
    fn connect(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Connector<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ConnectorComponent>
        + IsProviderFor<ConnectorComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ConnectorComponent,
    >>::Delegate: Connector<__Context__>,
{
    fn connect(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            ConnectorComponent,
        >>::Delegate as Connector<__Context__>>::connect(__context__)
    }
}
///Component marker for [`CanConnect`].
pub struct ConnectorComponent;
impl<__Context__> Connector<__Context__> for UseContext
where
    __Context__: CanConnect,
{
    fn connect(__context__: &__Context__) -> String {
        <__Context__ as CanConnect>::connect(__context__)
    }
}
impl<__Context__> IsProviderFor<ConnectorComponent, __Context__, ()> for UseContext
where
    __Context__: CanConnect,
{}
impl<__Context__, __Components__, __Path__> Connector<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Connector<__Context__>,
{
    fn connect(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Connector<__Context__>>::connect(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ConnectorComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ConnectorComponent, __Context__, ()>
        + Connector<__Context__>,
{}
impl<__Context__> CanConnect<__Context__> for ConnectByUrl
where
    __Context__: HasField<Symbol!("config"), Value = Config>,
{
    fn connect(__context__: &__Context__) -> String {
        let config: &Config = HasField::get_field(
            __context__,
            ::core::marker::PhantomData::<Symbol!("config")>,
        );
        config.url.clone()
    }
}
impl<__Context__> IsProviderFor<CanConnectComponent, __Context__, ()> for ConnectByUrl
where
    __Context__: HasField<Symbol!("config"), Value = Config>,
{}
///Provider `ConnectByUrl` for [`CanConnect`].
pub struct ConnectByUrl;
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
impl DelegateComponent<ConnectorComponent> for App {
    type Delegate = ConnectByUrl;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ConnectorComponent, __Context__, __Params__> for App
where
    ConnectByUrl: IsProviderFor<ConnectorComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ConnectorComponent, ()> for App {}
fn main() {}
