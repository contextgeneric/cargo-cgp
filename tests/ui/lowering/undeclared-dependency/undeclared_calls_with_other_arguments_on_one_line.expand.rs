#![feature(prelude_import)]
//! A `#[cgp_fn]` that calls an undeclared generic trait twice on one line, with arguments of
//! different types, beside an error that is not about CGP.
//!
//! The two calls need `CanPair<u8>` and `CanPair<bool>`. The tool merges two errors with one
//! headline on one line, without a look at their helps, so the second import does not show.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
        __Context__::pair(self, first)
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
        <__Provider__ as DelegateComponent<
            PairerComponent,
        >>::Delegate::pair(__context__, first)
    }
}
///Component marker for [`CanPair`].
pub struct PairerComponent;
impl<__Context__, A> Pairer<__Context__, A> for UseContext
where
    __Context__: CanPair<A>,
{
    fn pair(__context__: &__Context__, first: A) -> u32 {
        __Context__::pair(__context__, first)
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
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@A)>>::Output,
        >>::Delegate::pair(__context__, first)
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
///The trait for the `pair_both` operation.
pub trait PairBoth {
    ///The `pair_both` operation.
    fn pair_both(&self) -> u32;
}
impl<__Context__> PairBoth for __Context__ {
    fn pair_both(&self) -> u32 {
        self.pair(1_u8) + self.pair(true)
    }
}
///The trait for the `pair_twice` operation.
pub trait PairTwice {
    ///The `pair_twice` operation.
    fn pair_twice(&self) -> u32;
}
impl<__Context__> PairTwice for __Context__ {
    fn pair_twice(&self) -> u32 {
        self.pair(1_u8) + self.pair(2_u8)
    }
}
///The trait for the `pair_text` operation.
pub trait PairText {
    ///The `pair_text` operation.
    fn pair_text(&self) -> u32;
}
impl<__Context__> PairText for __Context__ {
    fn pair_text(&self) -> u32 {
        String::new().pair(1_u8)
    }
}
fn main() {}
