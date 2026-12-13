//! An open import with a lifetime argument of a hand-written trait's associated type whose alias
//! takes no lifetime. The open import passes the lifetime to the associated type and the alias, so
//! both reject it (`E0107`). The fix is to drop the lifetime, or give the type and its alias one.
//!
//! CGP error class: none yet; a mistake in a `#[cgp_module]` type or an open import, outside the
//! catalog.

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

pub trait HasView {
    type View;
}

pub struct ViewOf<Context>(pub core::marker::PhantomData<Context>);

pub type View<Context> = ViewOf<Context>;

#[cgp_fn]
#[use_type(HasView.{open View<'static>})]
pub fn make_view(&self) -> View<'static> {
    View(core::marker::PhantomData)
}

fn main() {}
