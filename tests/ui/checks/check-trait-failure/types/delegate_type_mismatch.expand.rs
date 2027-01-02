#![feature(prelude_import)]
//! A provider that pins what a table maps a key to, where the table maps it to another provider.
//!
//! `GreetPolitely` requires that `App` wire `NamerComponent` to `NameAda`, and `App` wires it to
//! `NameBob`. `SignWith` requires the same of its own table, which holds `NameBob` too. The tool
//! names both providers for each, and the type whose table holds the entry.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::component::DelegateComponent;
use cgp::prelude::*;
pub trait HasSpokenName {
    fn spoken_name(&self) -> String;
}
impl<__Context__> HasSpokenName for __Context__
where
    __Context__: Namer<__Context__>,
{
    fn spoken_name(&self) -> String {
        <__Context__ as Namer<__Context__>>::spoken_name(self)
    }
}
///Provider trait for [`HasSpokenName`]. A provider imports this trait's component key, [`NamerComponent`], beside it.
pub trait Namer<__Context__>: IsProviderFor<NamerComponent, __Context__, ()> {
    fn spoken_name(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Namer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<NamerComponent>
        + IsProviderFor<NamerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<NamerComponent>>::Delegate: Namer<__Context__>,
{
    fn spoken_name(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            NamerComponent,
        >>::Delegate as Namer<__Context__>>::spoken_name(__context__)
    }
}
///Component marker for [`HasSpokenName`].
pub struct NamerComponent;
impl<__Context__> Namer<__Context__> for UseContext
where
    __Context__: HasSpokenName,
{
    fn spoken_name(__context__: &__Context__) -> String {
        <__Context__ as HasSpokenName>::spoken_name(__context__)
    }
}
impl<__Context__> IsProviderFor<NamerComponent, __Context__, ()> for UseContext
where
    __Context__: HasSpokenName,
{}
impl<__Context__, __Components__, __Path__> Namer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Namer<__Context__>,
{
    fn spoken_name(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Namer<__Context__>>::spoken_name(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<NamerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<NamerComponent, __Context__, ()> + Namer<__Context__>,
{}
impl<__Context__> Namer<__Context__> for NameAda {
    fn spoken_name(__context__: &__Context__) -> String {
        "Ada".to_owned()
    }
}
impl<__Context__> IsProviderFor<NamerComponent, __Context__, ()> for NameAda {}
///Provider `NameAda` for [`Namer`].
pub struct NameAda;
impl<__Context__> Namer<__Context__> for NameBob {
    fn spoken_name(__context__: &__Context__) -> String {
        "Bob".to_owned()
    }
}
impl<__Context__> IsProviderFor<NamerComponent, __Context__, ()> for NameBob {}
///Provider `NameBob` for [`Namer`].
pub struct NameBob;
pub trait CanGreet {
    fn greet(&self) -> String;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> String {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> String {
        <__Context__ as CanGreet>::greet(__context__)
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
    fn greet(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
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
impl<__Context__> Greeter<__Context__> for GreetPolitely
where
    __Context__: DelegateComponent<NamerComponent, Delegate = NameAda>,
{
    fn greet(__context__: &__Context__) -> String {
        "good day".to_owned()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetPolitely
where
    __Context__: DelegateComponent<NamerComponent, Delegate = NameAda>,
{}
///Provider `GreetPolitely` for [`Greeter`].
pub struct GreetPolitely;
pub trait CanSign {
    fn sign(&self) -> String;
}
impl<__Context__> CanSign for __Context__
where
    __Context__: Signer<__Context__>,
{
    fn sign(&self) -> String {
        <__Context__ as Signer<__Context__>>::sign(self)
    }
}
///Provider trait for [`CanSign`]. A provider imports this trait's component key, [`SignerComponent`], beside it.
pub trait Signer<__Context__>: IsProviderFor<SignerComponent, __Context__, ()> {
    fn sign(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Signer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<SignerComponent>
        + IsProviderFor<SignerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<SignerComponent>>::Delegate: Signer<__Context__>,
{
    fn sign(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            SignerComponent,
        >>::Delegate as Signer<__Context__>>::sign(__context__)
    }
}
///Component marker for [`CanSign`].
pub struct SignerComponent;
impl<__Context__> Signer<__Context__> for UseContext
where
    __Context__: CanSign,
{
    fn sign(__context__: &__Context__) -> String {
        <__Context__ as CanSign>::sign(__context__)
    }
}
impl<__Context__> IsProviderFor<SignerComponent, __Context__, ()> for UseContext
where
    __Context__: CanSign,
{}
impl<__Context__, __Components__, __Path__> Signer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Signer<__Context__>,
{
    fn sign(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Signer<__Context__>>::sign(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<SignerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<SignerComponent, __Context__, ()> + Signer<__Context__>,
{}
impl<__Context__, Tone> Signer<__Context__> for SignWith<Tone>
where
    SignWith<Tone>: DelegateComponent<NamerComponent, Delegate = NameAda>,
{
    fn sign(__context__: &__Context__) -> String {
        "yours".to_owned()
    }
}
impl<__Context__, Tone> IsProviderFor<SignerComponent, __Context__, ()>
for SignWith<Tone>
where
    SignWith<Tone>: DelegateComponent<NamerComponent, Delegate = NameAda>,
{}
///Provider `SignWith` for [`Signer`].
pub struct SignWith<Tone>(pub ::core::marker::PhantomData<Tone>);
impl<Tone> DelegateComponent<NamerComponent> for SignWith<Tone> {
    type Delegate = NameBob;
}
impl<
    Tone,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<NamerComponent, __Context__, __Params__> for SignWith<Tone>
where
    NameBob: IsProviderFor<NamerComponent, __Context__, __Params__>,
{}
pub struct Polite;
pub struct App;
impl DelegateComponent<NamerComponent> for App {
    type Delegate = NameBob;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<NamerComponent, __Context__, __Params__> for App
where
    NameBob: IsProviderFor<NamerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetPolitely;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetPolitely: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SignerComponent> for App {
    type Delegate = SignWith<Polite>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for App
where
    SignWith<Polite>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
impl __CheckApp<SignerComponent, ()> for App {}
fn main() {}
