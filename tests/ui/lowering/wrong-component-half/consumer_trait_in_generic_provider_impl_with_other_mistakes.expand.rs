#![feature(prelude_import)]
//! `#[cgp_impl]` headers that name the consumer trait, for providers with parameters, on contexts
//! that do not meet the needs of the providers.
//!
//! Each header is `[CGP-E032]`. No context here has a field `name`, which `GreetNamed`,
//! `GreetWith<u8>`, and `ShowAny` read, and `String` is not `Copy` for `GreetCopied`, nor `Vec<u8>`
//! for `ShowCopied`. These mistakes stay once the headers are fixed. Each has a report of its own
//! but the last one, whose bound is on the component's parameter. The check of `Second` fails for
//! its header alone, and the tool drops it.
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
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}
impl<__Context__, Value> CanShow<Value> for __Context__
where
    __Context__: Shower<__Context__, Value>,
{
    fn show(&self, value: Value) {
        __Context__::show(self, value)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<
    __Context__,
    Value,
>: IsProviderFor<ShowerComponent, __Context__, (Value)> {
    fn show(__context__: &__Context__, value: Value);
}
impl<__Provider__, __Context__, Value> Shower<__Context__, Value> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, (Value)>,
    <__Provider__ as DelegateComponent<
        ShowerComponent,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: Value) {
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate::show(__context__, value)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__, Value> Shower<__Context__, Value> for UseContext
where
    __Context__: CanShow<Value>,
{
    fn show(__context__: &__Context__, value: Value) {
        __Context__::show(__context__, value)
    }
}
impl<__Context__, Value> IsProviderFor<ShowerComponent, __Context__, (Value)>
for UseContext
where
    __Context__: CanShow<Value>,
{}
impl<__Context__, Value, __Components__, __Path__> Shower<__Context__, Value>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: Shower<__Context__, Value>,
{
    fn show(__context__: &__Context__, value: Value) {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate::show(__context__, value)
    }
}
impl<
    __Context__,
    Value,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, (Value)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Value)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Value)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Value)>>::Output,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (Value)>
        + Shower<__Context__, Value>,
{}
pub struct GreetNamed<'a, T, const N: usize>(pub &'a [T; N]);
impl<'a, __Context__, T, const N: usize> CanGreet<__Context__> for GreetNamed<'a, T, N>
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
impl<
    'a,
    __Context__,
    T,
    const N: usize,
> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetNamed<'a, T, N>
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{}
impl<__Context__, T: Copy> CanGreet<__Context__> for GreetCopied<T> {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__, T: Copy> IsProviderFor<CanGreetComponent, __Context__, ()>
for GreetCopied<T> {}
///Provider `GreetCopied` for [`CanGreet`].
pub struct GreetCopied<T>(pub ::core::marker::PhantomData<T>);
pub struct GreetWith<T>(pub T);
impl<__Context__> CanGreet<__Context__> for GreetWith<u8>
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
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetWith<u8>
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{}
impl<__Context__> CanGreet<__Context__> for GreetWith<u16> {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetWith<u16> {}
impl<__Context__, Value> CanShow<__Context__, Value> for ShowAny
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    fn show(__context__: &__Context__, _value: Value) {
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
impl<__Context__, Value> IsProviderFor<CanShowComponent, __Context__, (Value)>
for ShowAny
where
    __Context__: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{}
///Provider `ShowAny` for [`CanShow`].
pub struct ShowAny;
impl<__Context__, Value: Copy> CanShow<__Context__, Value> for ShowCopied {
    fn show(__context__: &__Context__, _value: Value) {}
}
impl<__Context__, Value: Copy> IsProviderFor<CanShowComponent, __Context__, (Value)>
for ShowCopied {}
///Provider `ShowCopied` for [`CanShow`].
pub struct ShowCopied;
pub struct Named;
impl DelegateComponent<GreeterComponent> for Named {
    type Delegate = GreetNamed<'static, u8, 3>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Named
where
    GreetNamed<'static, u8, 3>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for Named {
    type Delegate = ShowAny;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Named
where
    ShowAny: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckNamed<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckNamed<GreeterComponent, ()> for Named {}
impl __CheckNamed<ShowerComponent, u8> for Named {}
pub struct Copied;
impl DelegateComponent<GreeterComponent> for Copied {
    type Delegate = GreetCopied<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Copied
where
    GreetCopied<String>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ShowerComponent> for Copied {
    type Delegate = ShowCopied;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Copied
where
    ShowCopied: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __CheckCopied<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckCopied<GreeterComponent, ()> for Copied {}
impl __CheckCopied<ShowerComponent, Vec<u8>> for Copied {}
pub struct First;
impl DelegateComponent<GreeterComponent> for First {
    type Delegate = GreetWith<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for First
where
    GreetWith<u8>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckFirst<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckFirst<GreeterComponent, ()> for First {}
pub struct Second;
impl DelegateComponent<GreeterComponent> for Second {
    type Delegate = GreetWith<u16>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Second
where
    GreetWith<u16>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckSecond<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckSecond<GreeterComponent, ()> for Second {}
fn main() {}
