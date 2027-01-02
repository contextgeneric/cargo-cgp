#![feature(prelude_import)]
//! A provider header whose derived component name is another struct of the program, checked on a
//! context with the check's own parameter.
//!
//! The header is `[CGP-E070]`. `App<T>` also lacks the field `name`, and the output does not say
//! so. The tool does not search for the causes of a check that holds a type parameter, so it takes
//! this one for a consequence of the header alone. The field shows once the header is fixed.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md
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
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreetKey`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreetKey, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreetKey> + IsProviderFor<GreetKey, __Context__, ()>,
    <__Provider__ as DelegateComponent<GreetKey>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            GreetKey,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreetKey;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreetKey, __Context__, ()> for UseContext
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
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<__Context__, __Components__, __Path__> IsProviderFor<GreetKey, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreetKey, __Context__, ()> + Greeter<__Context__>,
{}
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for GreetByName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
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
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByName
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str>>,
{}
///Provider `GreetByName` for [`Greeter`].
pub struct GreetByName;
pub struct App<T>(pub T);
impl<T> DelegateComponent<GreetKey> for App<T> {
    type Delegate = GreetByName;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<GreetKey, __Context__, __Params__>
for App<T>
where
    GreetByName: IsProviderFor<GreetKey, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<T> __CheckApp<GreetKey, ()> for App<T> {}
fn main() {}
