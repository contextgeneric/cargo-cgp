#![feature(prelude_import)]
//! A higher-order provider that calls an inner provider it never imports twice on one line, with
//! arguments of different types, beside an error that is not about CGP.
//!
//! The two calls need `Pairer<u8>` and `Pairer<bool>`. The headlines name the inner provider alone,
//! so only the helps tell the two apart, and the tool has to report both.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanPair<A> {
    fn pair(&self, first: A) -> u32;
}
impl<__Context__, A> CanPair<A> for __Context__
where
    __Context__: Pairer<__Context__, A>,
{
    fn pair(&self, first: A) -> u32 {
        <__Context__ as Pairer<__Context__, A>>::pair(self, first)
    }
}
///Provider trait for [`CanPair`]. A provider imports this trait's component key, [`PairerComponent`], beside it.
pub trait Pairer<__Context__, A>: IsProviderFor<PairerComponent, __Context__, (A)> {
    fn pair(__context__: &__Context__, first: A) -> u32;
}
impl<__Provider__, __Context__, A> Pairer<__Context__, A> for __Provider__
where
    __Provider__: DelegateComponent<PairerComponent>
        + IsProviderFor<PairerComponent, __Context__, (A)>,
    <__Provider__ as DelegateComponent<
        PairerComponent,
    >>::Delegate: Pairer<__Context__, A>,
{
    fn pair(__context__: &__Context__, first: A) -> u32 {
        <<__Provider__ as DelegateComponent<
            PairerComponent,
        >>::Delegate as Pairer<__Context__, A>>::pair(__context__, first)
    }
}
///Component marker for [`CanPair`].
pub struct PairerComponent;
impl<__Context__, A> Pairer<__Context__, A> for UseContext
where
    __Context__: CanPair<A>,
{
    fn pair(__context__: &__Context__, first: A) -> u32 {
        <__Context__ as CanPair<A>>::pair(__context__, first)
    }
}
impl<__Context__, A> IsProviderFor<PairerComponent, __Context__, (A)> for UseContext
where
    __Context__: CanPair<A>,
{}
impl<__Context__, A, __Components__, __Path__> Pairer<__Context__, A>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@A)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@A)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@A)>>::Output,
    >>::Delegate: Pairer<__Context__, A>,
{
    fn pair(__context__: &__Context__, first: A) -> u32 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@A)>>::Output,
        >>::Delegate as Pairer<__Context__, A>>::pair(__context__, first)
    }
}
impl<
    __Context__,
    A,
    __Components__,
    __Path__,
> IsProviderFor<PairerComponent, __Context__, (A)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@A)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@A)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@A)>>::Output,
    >>::Delegate: IsProviderFor<PairerComponent, __Context__, (A)>
        + Pairer<__Context__, A>,
{}
pub trait CanPairBoth {
    fn pair_both(&self) -> u32;
}
impl<__Context__> CanPairBoth for __Context__
where
    __Context__: BothPairer<__Context__>,
{
    fn pair_both(&self) -> u32 {
        <__Context__ as BothPairer<__Context__>>::pair_both(self)
    }
}
///Provider trait for [`CanPairBoth`]. A provider imports this trait's component key, [`BothPairerComponent`], beside it.
pub trait BothPairer<__Context__>: IsProviderFor<BothPairerComponent, __Context__, ()> {
    fn pair_both(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> BothPairer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<BothPairerComponent>
        + IsProviderFor<BothPairerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        BothPairerComponent,
    >>::Delegate: BothPairer<__Context__>,
{
    fn pair_both(__context__: &__Context__) -> u32 {
        <<__Provider__ as DelegateComponent<
            BothPairerComponent,
        >>::Delegate as BothPairer<__Context__>>::pair_both(__context__)
    }
}
///Component marker for [`CanPairBoth`].
pub struct BothPairerComponent;
impl<__Context__> BothPairer<__Context__> for UseContext
where
    __Context__: CanPairBoth,
{
    fn pair_both(__context__: &__Context__) -> u32 {
        <__Context__ as CanPairBoth>::pair_both(__context__)
    }
}
impl<__Context__> IsProviderFor<BothPairerComponent, __Context__, ()> for UseContext
where
    __Context__: CanPairBoth,
{}
impl<__Context__, __Components__, __Path__> BothPairer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: BothPairer<__Context__>,
{
    fn pair_both(__context__: &__Context__) -> u32 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as BothPairer<__Context__>>::pair_both(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<BothPairerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<BothPairerComponent, __Context__, ()>
        + BothPairer<__Context__>,
{}
impl<__Context__, Inner> BothPairer<__Context__> for PairWith<Inner> {
    fn pair_both(__context__: &__Context__) -> u32 {
        Inner::pair(__context__, 1_u8) + Inner::pair(__context__, true)
    }
}
impl<__Context__, Inner> IsProviderFor<BothPairerComponent, __Context__, ()>
for PairWith<Inner> {}
///Provider `PairWith` for [`BothPairer`].
pub struct PairWith<Inner>(pub ::core::marker::PhantomData<Inner>);
pub fn pair_text() -> u32 {
    String::new().pair(1_u8)
}
fn main() {}
