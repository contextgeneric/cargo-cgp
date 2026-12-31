#![feature(prelude_import)]
//! A provider that pins an entry of its own table, reached in other ways than a plain check.
//!
//! `SignWith` requires that its own table map `NamerComponent` to `NameAda`, and the table maps it
//! to `NameBob`. `Letter` uses the provider as an inner one, `Memo` checks it through
//! `#[check_providers]`, and `Note` is called without a check. `SignShared` requires the same, and
//! its table takes `NameBob` from a namespace. The output names both providers for each.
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
///Wiring table for the `SharedNames` namespace.
pub struct __SharedNamesComponents;
///The `SharedNames` namespace's wiring table.
pub trait SharedNames<__Table__> {
    ///The provider table the `SharedNames` namespace delegates to.
    type Delegate;
}
impl<__Table__> SharedNames<__Table__> for NamerComponent {
    type Delegate = NameBob;
}
impl<__Context__, Tone> Signer<__Context__> for SignShared<Tone>
where
    SignShared<Tone>: DelegateComponent<NamerComponent, Delegate = NameAda>,
{
    fn sign(__context__: &__Context__) -> String {
        "ours".to_owned()
    }
}
impl<__Context__, Tone> IsProviderFor<SignerComponent, __Context__, ()>
for SignShared<Tone>
where
    SignShared<Tone>: DelegateComponent<NamerComponent, Delegate = NameAda>,
{}
///Provider `SignShared` for [`Signer`].
pub struct SignShared<Tone>(pub ::core::marker::PhantomData<Tone>);
impl<Tone, __Key__, __Value__> DelegateComponent<__Key__> for SignShared<Tone>
where
    __Key__: SharedNames<SignShared<Tone>, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    Tone,
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for SignShared<Tone>
where
    __Key__: SharedNames<SignShared<Tone>, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<__Context__, Inner> Signer<__Context__> for SignTwice<Inner>
where
    Inner: Signer<__Context__>,
{
    fn sign(__context__: &__Context__) -> String {
        Inner::sign(__context__) + &Inner::sign(__context__)
    }
}
impl<__Context__, Inner> IsProviderFor<SignerComponent, __Context__, ()>
for SignTwice<Inner>
where
    Inner: IsProviderFor<SignerComponent, __Context__, ()> + Signer<__Context__>,
{}
///Provider `SignTwice` for [`Signer`].
pub struct SignTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
pub struct Polite;
pub struct Letter;
pub struct Memo;
pub struct Note;
pub struct Card;
impl DelegateComponent<SignerComponent> for Letter {
    type Delegate = SignTwice<SignWith<Polite>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for Letter
where
    SignTwice<SignWith<Polite>>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SignerComponent> for Memo {
    type Delegate = SignWith<Polite>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for Memo
where
    SignWith<Polite>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SignerComponent> for Note {
    type Delegate = SignWith<Polite>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for Note
where
    SignWith<Polite>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SignerComponent> for Card {
    type Delegate = SignShared<Polite>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SignerComponent, __Context__, __Params__> for Card
where
    SignShared<Polite>: IsProviderFor<SignerComponent, __Context__, __Params__>,
{}
trait __CheckLetter<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckLetter<SignerComponent, ()> for Letter {}
trait __CheckMemo<
    __Component__,
    __Context__,
    __Params__: ?Sized,
>: IsProviderFor<__Component__, __Context__, __Params__> {}
impl __CheckMemo<SignerComponent, Memo, ()> for SignWith<Polite> {}
trait __CheckCard<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckCard<SignerComponent, ()> for Card {}
fn main() {
    Note.sign();
}
