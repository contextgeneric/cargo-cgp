#![feature(prelude_import)]
//! A `#[cgp_impl]` header that names the consumer trait, for a provider with a lifetime and two
//! types, wired alone and inside another provider.
//!
//! The header is `[CGP-E032]`. The check of `App` fails for that alone, so the tool drops it.
//! `Nested` has no field `name` either, which stays once the header is fixed, so its check has a
//! report. Beside the missing field stands a second cause, the `AsRef<str>` bound on the type of
//! that field, which goes away with the field.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        __Context__::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        __Context__::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<'a, __Context__, T: 'a, U> CanGreet<__Context__> for GreetNamed<'a, T, U>
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    fn greet(__context__: &__Context__) {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(
                __context__,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        );
        {
            ::std::io::_print(format_args!("{0}\n", name));
        };
    }
}
impl<'a, __Context__, T: 'a, U> IsProviderFor<CanGreetComponent, __Context__, ()>
for GreetNamed<'a, T, U>
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{}
///Provider `GreetNamed` for [`CanGreet`].
pub struct GreetNamed<'a, T, U>(pub ::core::marker::PhantomData<(Life<'a>, T, U)>);
impl<__Context__, Inner> Greeter<__Context__> for GreetTwice<Inner>
where
    Inner: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        Inner::greet(__context__);
        Inner::greet(__context__);
    }
}
impl<__Context__, Inner> IsProviderFor<GreeterComponent, __Context__, ()>
for GreetTwice<Inner>
where
    Inner: IsProviderFor<GreeterComponent, __Context__, ()> + Greeter<__Context__>,
{}
///Provider `GreetTwice` for [`Greeter`].
pub struct GreetTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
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
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetNamed<'static, u8, Vec<u8>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetNamed<
        'static,
        u8,
        Vec<u8>,
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
pub struct Nested;
impl DelegateComponent<GreeterComponent> for Nested {
    type Delegate = GreetTwice<GreetNamed<'static, u8, u8>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Nested
where
    GreetTwice<
        GreetNamed<'static, u8, u8>,
    >: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckNested<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckNested<GreeterComponent, ()> for Nested {}
fn main() {}
