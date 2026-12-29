#![feature(prelude_import)]
//! A wrapper of a context whose own impl of an ordinary trait stands beside an impl for any type.
//!
//! `Server<App>` has two impls of `CanServe`. The one for the wrapper needs `App: CanShow`, whose
//! provider reads the field `name`, which `App` lacks. The other takes every `IsSmall` type. The
//! wrapper-chain anchor should follow the wrapper's own impl, wherever it is defined.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow {
    fn show(&self) -> String;
}
impl<__Context__> CanShow for __Context__
where
    __Context__: Shower<__Context__>,
{
    fn show(&self) -> String {
        <__Context__ as Shower<__Context__>>::show(self)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__>: IsProviderFor<ShowerComponent, __Context__, ()> {
    fn show(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Shower<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<ShowerComponent>>::Delegate: Shower<__Context__>,
{
    fn show(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__>>::show(__context__)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__> Shower<__Context__> for UseContext
where
    __Context__: CanShow,
{
    fn show(__context__: &__Context__) -> String {
        <__Context__ as CanShow>::show(__context__)
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, ()> for UseContext
where
    __Context__: CanShow,
{}
impl<__Context__, __Components__, __Path__> Shower<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Shower<__Context__>,
{
    fn show(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Shower<__Context__>>::show(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, ()> + Shower<__Context__>,
{}
impl<__Context__> Shower<__Context__> for ShowName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{
    fn show(__context__: &__Context__) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        name.to_owned()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, ()> for ShowName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `ShowName` for [`Shower`].
pub struct ShowName;
pub trait IsSmall {}
pub trait CanServe {}
pub struct Server<Context>(pub Context);
impl<Context: CanShow> CanServe for Server<Context> {}
impl<Value: IsSmall> CanServe for Value {}
pub struct App {
    pub port: u16,
}
impl HasField<Symbol!("port")> for App {
    type Value = u16;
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
impl DelegateComponent<ShowerComponent> for App {
    type Delegate = ShowName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for App
where
    ShowName: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
pub trait CanStart: CanServe {}
impl CanStart for Server<App> {}
fn main() {}
