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

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E113 CGP-E117

use cgp::prelude::*;

pub struct Cents(pub u64);

#[derive(Default)]
pub struct Dollars(pub u64);

#[cgp_component(CentsStorer)]
pub trait CanStoreCents {
    fn store_cents(&self, amount: Cents);
}

#[cgp_component(AmountStorer)]
pub trait CanStore<Amount> {
    fn store(&self, amount: Amount);
}

#[cgp_impl(new DiscardCents)]
impl CentsStorer {
    fn store_cents(&self, _amount: Cents) {}
}

#[cgp_impl(new StoreAsCents)]
#[uses(CanStoreCents)]
impl<Amount: Into<Cents>> AmountStorer<Amount> {
    fn store(&self, amount: Amount) {
        self.store_cents(amount.into());
    }
}

#[cgp_component(FeeCharger)]
pub trait CanChargeFee {
    fn charge_fee(&self);
}

#[cgp_impl(new ChargeFee<Fee>)]
#[uses(CanStoreCents)]
impl<Fee: Default + Into<Cents>> FeeCharger {
    fn charge_fee(&self) {
        self.store_cents(Fee::default().into());
    }
}

pub struct Checked;

pub struct Called;

pub struct Biller;

pub struct Ledger;

delegate_components! {
    Checked {
        CentsStorerComponent: DiscardCents,
        AmountStorerComponent: StoreAsCents,
    }
}

delegate_components! {
    Called {
        CentsStorerComponent: DiscardCents,
        AmountStorerComponent: StoreAsCents,
    }
}

delegate_components! {
    Biller {
        CentsStorerComponent: DiscardCents,
        FeeChargerComponent: ChargeFee<Dollars>,
    }
}

delegate_components! {
    Ledger {
        AmountStorerComponent: StoreAsCents,
    }
}

check_components! {
    Checked {
        AmountStorerComponent: Dollars,
    }
}

check_components! {
    Ledger {
        AmountStorerComponent: Dollars,
    }
}

pub fn store_one(called: &Called) {
    called.store(Dollars(1));
}

pub fn charge_one(biller: &Biller) {
    biller.charge_fee();
}

fn main() {}
