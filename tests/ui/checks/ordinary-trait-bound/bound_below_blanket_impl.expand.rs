#![feature(prelude_import)]
//! A bound that fails behind a blanket impl, below the bound that the provider names.
//!
//! `StoreAsCents` needs `Dollars: Into<Cents>`, which the standard library implements for each type
//! that `Cents` is made from. So `Cents: From<Dollars>` is what the program lacks. The headline
//! names it at the check of `Checked` and at the call `called.store`, and the chain ends at the
//! bound of the provider. `Ledger` also lacks a component, so its headline counts two causes. For
//! `biller.charge_fee`, rustc's `E0599` does not say that its bound is below that of the provider,
//! so the headline has the bound of the provider.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Cents(pub u64);
pub struct Dollars(pub u64);
#[automatically_derived]
impl ::core::default::Default for Dollars {
    #[inline]
    fn default() -> Self {
        Dollars(::core::default::Default::default())
    }
}
pub trait CanStoreCents {
    fn store_cents(&self, amount: Cents);
}
impl<__Context__> CanStoreCents for __Context__
where
    __Context__: CentsStorer<__Context__>,
{
    fn store_cents(&self, amount: Cents) {
        <__Context__ as CentsStorer<__Context__>>::store_cents(self, amount)
    }
}
///Provider trait for [`CanStoreCents`]. A provider imports this trait's component key, [`CentsStorerComponent`], beside it.
pub trait CentsStorer<
    __Context__,
>: IsProviderFor<CentsStorerComponent, __Context__, ()> {
    fn store_cents(__context__: &__Context__, amount: Cents);
}
impl<__Provider__, __Context__> CentsStorer<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CentsStorerComponent>
        + IsProviderFor<CentsStorerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CentsStorerComponent,
    >>::Delegate: CentsStorer<__Context__>,
{
    fn store_cents(__context__: &__Context__, amount: Cents) {
        <<__Provider__ as DelegateComponent<
            CentsStorerComponent,
        >>::Delegate as CentsStorer<__Context__>>::store_cents(__context__, amount)
    }
}
///Component marker for [`CanStoreCents`].
pub struct CentsStorerComponent;
impl<__Context__> CentsStorer<__Context__> for UseContext
where
    __Context__: CanStoreCents,
{
    fn store_cents(__context__: &__Context__, amount: Cents) {
        <__Context__ as CanStoreCents>::store_cents(__context__, amount)
    }
}
impl<__Context__> IsProviderFor<CentsStorerComponent, __Context__, ()> for UseContext
where
    __Context__: CanStoreCents,
{}
impl<__Context__, __Components__, __Path__> CentsStorer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: CentsStorer<__Context__>,
{
    fn store_cents(__context__: &__Context__, amount: Cents) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as CentsStorer<__Context__>>::store_cents(__context__, amount)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CentsStorerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CentsStorerComponent, __Context__, ()>
        + CentsStorer<__Context__>,
{}
pub trait CanStore<Amount> {
    fn store(&self, amount: Amount);
}
impl<__Context__, Amount> CanStore<Amount> for __Context__
where
    __Context__: AmountStorer<__Context__, Amount>,
{
    fn store(&self, amount: Amount) {
        <__Context__ as AmountStorer<__Context__, Amount>>::store(self, amount)
    }
}
///Provider trait for [`CanStore`]. A provider imports this trait's component key, [`AmountStorerComponent`], beside it.
pub trait AmountStorer<
    __Context__,
    Amount,
>: IsProviderFor<AmountStorerComponent, __Context__, (Amount)> {
    fn store(__context__: &__Context__, amount: Amount);
}
impl<__Provider__, __Context__, Amount> AmountStorer<__Context__, Amount>
for __Provider__
where
    __Provider__: DelegateComponent<AmountStorerComponent>
        + IsProviderFor<AmountStorerComponent, __Context__, (Amount)>,
    <__Provider__ as DelegateComponent<
        AmountStorerComponent,
    >>::Delegate: AmountStorer<__Context__, Amount>,
{
    fn store(__context__: &__Context__, amount: Amount) {
        <<__Provider__ as DelegateComponent<
            AmountStorerComponent,
        >>::Delegate as AmountStorer<__Context__, Amount>>::store(__context__, amount)
    }
}
///Component marker for [`CanStore`].
pub struct AmountStorerComponent;
impl<__Context__, Amount> AmountStorer<__Context__, Amount> for UseContext
where
    __Context__: CanStore<Amount>,
{
    fn store(__context__: &__Context__, amount: Amount) {
        <__Context__ as CanStore<Amount>>::store(__context__, amount)
    }
}
impl<__Context__, Amount> IsProviderFor<AmountStorerComponent, __Context__, (Amount)>
for UseContext
where
    __Context__: CanStore<Amount>,
{}
impl<__Context__, Amount, __Components__, __Path__> AmountStorer<__Context__, Amount>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Amount)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Amount)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Amount)>>::Output,
    >>::Delegate: AmountStorer<__Context__, Amount>,
{
    fn store(__context__: &__Context__, amount: Amount) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Amount)>>::Output,
        >>::Delegate as AmountStorer<__Context__, Amount>>::store(__context__, amount)
    }
}
impl<
    __Context__,
    Amount,
    __Components__,
    __Path__,
> IsProviderFor<AmountStorerComponent, __Context__, (Amount)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Amount)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Amount)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Amount)>>::Output,
    >>::Delegate: IsProviderFor<AmountStorerComponent, __Context__, (Amount)>
        + AmountStorer<__Context__, Amount>,
{}
impl<__Context__> CentsStorer<__Context__> for DiscardCents {
    fn store_cents(__context__: &__Context__, _amount: Cents) {}
}
impl<__Context__> IsProviderFor<CentsStorerComponent, __Context__, ()> for DiscardCents {}
///Provider `DiscardCents` for [`CentsStorer`].
pub struct DiscardCents;
impl<__Context__, Amount: Into<Cents>> AmountStorer<__Context__, Amount> for StoreAsCents
where
    __Context__: CanStoreCents,
{
    fn store(__context__: &__Context__, amount: Amount) {
        __context__.store_cents(amount.into());
    }
}
impl<
    __Context__,
    Amount: Into<Cents>,
> IsProviderFor<AmountStorerComponent, __Context__, (Amount)> for StoreAsCents
where
    __Context__: CanStoreCents,
{}
///Provider `StoreAsCents` for [`AmountStorer`].
pub struct StoreAsCents;
pub trait CanChargeFee {
    fn charge_fee(&self);
}
impl<__Context__> CanChargeFee for __Context__
where
    __Context__: FeeCharger<__Context__>,
{
    fn charge_fee(&self) {
        <__Context__ as FeeCharger<__Context__>>::charge_fee(self)
    }
}
///Provider trait for [`CanChargeFee`]. A provider imports this trait's component key, [`FeeChargerComponent`], beside it.
pub trait FeeCharger<__Context__>: IsProviderFor<FeeChargerComponent, __Context__, ()> {
    fn charge_fee(__context__: &__Context__);
}
impl<__Provider__, __Context__> FeeCharger<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<FeeChargerComponent>
        + IsProviderFor<FeeChargerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        FeeChargerComponent,
    >>::Delegate: FeeCharger<__Context__>,
{
    fn charge_fee(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            FeeChargerComponent,
        >>::Delegate as FeeCharger<__Context__>>::charge_fee(__context__)
    }
}
///Component marker for [`CanChargeFee`].
pub struct FeeChargerComponent;
impl<__Context__> FeeCharger<__Context__> for UseContext
where
    __Context__: CanChargeFee,
{
    fn charge_fee(__context__: &__Context__) {
        <__Context__ as CanChargeFee>::charge_fee(__context__)
    }
}
impl<__Context__> IsProviderFor<FeeChargerComponent, __Context__, ()> for UseContext
where
    __Context__: CanChargeFee,
{}
impl<__Context__, __Components__, __Path__> FeeCharger<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: FeeCharger<__Context__>,
{
    fn charge_fee(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as FeeCharger<__Context__>>::charge_fee(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<FeeChargerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<FeeChargerComponent, __Context__, ()>
        + FeeCharger<__Context__>,
{}
impl<__Context__, Fee: Default + Into<Cents>> FeeCharger<__Context__> for ChargeFee<Fee>
where
    __Context__: CanStoreCents,
{
    fn charge_fee(__context__: &__Context__) {
        __context__.store_cents(Fee::default().into());
    }
}
impl<
    __Context__,
    Fee: Default + Into<Cents>,
> IsProviderFor<FeeChargerComponent, __Context__, ()> for ChargeFee<Fee>
where
    __Context__: CanStoreCents,
{}
///Provider `ChargeFee` for [`FeeCharger`].
pub struct ChargeFee<Fee>(pub ::core::marker::PhantomData<Fee>);
pub struct Checked;
pub struct Called;
pub struct Biller;
pub struct Ledger;
impl DelegateComponent<CentsStorerComponent> for Checked {
    type Delegate = DiscardCents;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CentsStorerComponent, __Context__, __Params__> for Checked
where
    DiscardCents: IsProviderFor<CentsStorerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<AmountStorerComponent> for Checked {
    type Delegate = StoreAsCents;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AmountStorerComponent, __Context__, __Params__> for Checked
where
    StoreAsCents: IsProviderFor<AmountStorerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<CentsStorerComponent> for Called {
    type Delegate = DiscardCents;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CentsStorerComponent, __Context__, __Params__> for Called
where
    DiscardCents: IsProviderFor<CentsStorerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<AmountStorerComponent> for Called {
    type Delegate = StoreAsCents;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AmountStorerComponent, __Context__, __Params__> for Called
where
    StoreAsCents: IsProviderFor<AmountStorerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<CentsStorerComponent> for Biller {
    type Delegate = DiscardCents;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CentsStorerComponent, __Context__, __Params__> for Biller
where
    DiscardCents: IsProviderFor<CentsStorerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<FeeChargerComponent> for Biller {
    type Delegate = ChargeFee<Dollars>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FeeChargerComponent, __Context__, __Params__> for Biller
where
    ChargeFee<Dollars>: IsProviderFor<FeeChargerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<AmountStorerComponent> for Ledger {
    type Delegate = StoreAsCents;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<AmountStorerComponent, __Context__, __Params__> for Ledger
where
    StoreAsCents: IsProviderFor<AmountStorerComponent, __Context__, __Params__>,
{}
trait __CheckChecked<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckChecked<AmountStorerComponent, Dollars> for Checked {}
trait __CheckLedger<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckLedger<AmountStorerComponent, Dollars> for Ledger {}
pub fn store_one(called: &Called) {
    called.store(Dollars(1));
}
pub fn charge_one(biller: &Biller) {
    biller.charge_fee();
}
fn main() {}
