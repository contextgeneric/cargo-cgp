#![feature(prelude_import)]
//! A checked provider whose header leaves out its key's lifetime, with a second mistake.
//!
//! `App` meets the provider's needs, so the header is its only mistake, and the check of `App`
//! gives no error of its own. `Robot` also lacks the field `default`, which has to stay reported
//! beside the header. The tool does not take the `E0726` of the header, so rustc's suggestion of
//! `Reader<'_><'a>` stands.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::types::Life;
use cgp::prelude::*;
pub trait CanRead<'a> {
    fn read(&self, source: &'a str) -> &'a str;
}
impl<'a, __Context__> CanRead<'a> for __Context__
where
    __Context__: Reader<'a, __Context__>,
{
    fn read(&self, source: &'a str) -> &'a str {
        __Context__::read(self, source)
    }
}
///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
pub trait Reader<
    'a,
    __Context__,
>: IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)> {
    fn read(__context__: &__Context__, source: &'a str) -> &'a str;
}
impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<ReaderComponent<'a>>
        + IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        ReaderComponent<'a>,
    >>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <__Provider__ as DelegateComponent<
            ReaderComponent<'a>,
        >>::Delegate::read(__context__, source)
    }
}
///Component marker for [`CanRead`].
pub struct ReaderComponent<'a>(pub ::core::marker::PhantomData<Life<'a>>);
impl<'a, __Context__> Reader<'a, __Context__> for UseContext
where
    __Context__: CanRead<'a>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        __Context__::read(__context__, source)
    }
}
impl<'a, __Context__> IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: CanRead<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Reader<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate::read(__context__, source)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Reader<'a, __Context__>,
{}
impl<'a, __Context__> Reader<'a, __Context__> for ReadText
where
    __Context__: HasField<
        Symbol!("default"),
        Value: ::core::convert::AsRef<str> + 'static,
    >,
{
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        let default: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("default")>,
            ),
        );
        {
            ::std::io::_print(format_args!("the default is {0}\n", default));
        };
        source
    }
}
impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
for ReadText
where
    __Context__: HasField<
        Symbol!("default"),
        Value: ::core::convert::AsRef<str> + 'static,
    >,
{}
///Provider `ReadText` for [`Reader`].
pub struct ReadText;
pub struct App {
    pub default: String,
}
impl HasField<Symbol!("default")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("default")>,
    ) -> &Self::Value {
        &self.default
    }
}
impl HasFieldMut<Symbol!("default")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("default")>,
    ) -> &mut Self::Value {
        &mut self.default
    }
}
pub struct Robot {
    pub name: String,
}
impl HasField<Symbol!("name")> for Robot {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Robot {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
impl<'a> DelegateComponent<ReaderComponent<'a>> for App {
    type Delegate = ReadText;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReaderComponent<'a>, __Context__, __Params__> for App
where
    ReadText: IsProviderFor<ReaderComponent<'a>, __Context__, __Params__>,
{}
impl<'a> DelegateComponent<ReaderComponent<'a>> for Robot {
    type Delegate = ReadText;
}
impl<
    'a,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ReaderComponent<'a>, __Context__, __Params__> for Robot
where
    ReadText: IsProviderFor<ReaderComponent<'a>, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<'a> __CheckApp<ReaderComponent<'a>, Life<'a>> for App {}
trait __CheckRobot<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<'a> __CheckRobot<ReaderComponent<'a>, Life<'a>> for Robot {}
fn main() {}
