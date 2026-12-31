#![feature(prelude_import)]
//! Providers that ask for an entry of their own table by a bound, which the table lacks.
//!
//! `SignWith` has another entry, `SignShared` none at all, and `SignByPath` asks for a path. Each
//! one implements `Signer` too, so its lookup could be taken for the one that the compiler tries
//! when a provider's own impl does not match. But it asks for another key than `Signer`'s. The
//! cause names the missing entry and the provider that asks for it, `[CGP-E114]`, in a check and
//! under `#[check_providers]`. The call on `App` has the cause of its check, and is left out.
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
impl<__Context__> Namer<__Context__> for NameBob {
    fn spoken_name(__context__: &__Context__) -> String {
        "Bob".to_owned()
    }
}
impl<__Context__> IsProviderFor<NamerComponent, __Context__, ()> for NameBob {}
///Provider `NameBob` for [`Namer`].
pub struct NameBob;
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
/// Asks for the entry of a component, where its table has another one.
impl<__Context__, Tone> Signer<__Context__> for SignWith<Tone>
where
    SignWith<Tone>: DelegateComponent<NamerComponent>,
{
    fn sign(__context__: &__Context__) -> String {
        "yours".to_owned()
    }
}
impl<__Context__, Tone> IsProviderFor<SignerComponent, __Context__, ()>
for SignWith<Tone>
where
    SignWith<Tone>: DelegateComponent<NamerComponent>,
{}
///Provider `SignWith` for [`Signer`].
pub struct SignWith<Tone>(pub ::core::marker::PhantomData<Tone>);
pub struct SpareComponent;
impl<Tone> DelegateComponent<SpareComponent> for SignWith<Tone> {
    type Delegate = NameBob;
}
impl<
    Tone,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SpareComponent, __Context__, __Params__> for SignWith<Tone>
where
    NameBob: IsProviderFor<SpareComponent, __Context__, __Params__>,
{}
/// Asks for the entry of a component, where its table is empty.
impl<__Context__, Tone> Signer<__Context__> for SignShared<Tone>
where
    SignShared<Tone>: DelegateComponent<NamerComponent>,
{
    fn sign(__context__: &__Context__) -> String {
        "ours".to_owned()
    }
}
impl<__Context__, Tone> IsProviderFor<SignerComponent, __Context__, ()>
for SignShared<Tone>
where
    SignShared<Tone>: DelegateComponent<NamerComponent>,
{}
///Provider `SignShared` for [`Signer`].
pub struct SignShared<Tone>(pub ::core::marker::PhantomData<Tone>);
/// Asks for the entry of a path.
impl<__Context__, Tone> Signer<__Context__> for SignByPath<Tone>
where
    SignByPath<Tone>: DelegateComponent<Path!(@app.NamerComponent)>,
{
    fn sign(__context__: &__Context__) -> String {
        "theirs".to_owned()
    }
}
impl<__Context__, Tone> IsProviderFor<SignerComponent, __Context__, ()>
for SignByPath<Tone>
where
    SignByPath<Tone>: DelegateComponent<Path!(@app.NamerComponent)>,
{}
///Provider `SignByPath` for [`Signer`].
pub struct SignByPath<Tone>(pub ::core::marker::PhantomData<Tone>);
pub struct Polite;
pub struct App;
pub struct Shop;
pub struct Office;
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
impl DelegateComponent<SignerComponent> for Shop {
    type Delegate = SignShared<Polite>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for Shop
where
    SignShared<Polite>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SignerComponent> for Office {
    type Delegate = SignByPath<Polite>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for Office
where
    SignByPath<Polite>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<SignerComponent, ()> for App {}
trait __CheckShop<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckShop<SignerComponent, Shop, ()> for SignShared<Polite> {}
trait __CheckOffice<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckOffice<SignerComponent, ()> for Office {}
pub fn sign_all() -> String {
    App.sign()
}
fn main() {}
