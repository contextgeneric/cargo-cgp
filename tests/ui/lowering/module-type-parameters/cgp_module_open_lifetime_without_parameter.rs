//! An open import that gives a lifetime argument to a hand-written trait's associated type, whose
//! type and alias take none. The open import passes the lifetime to both, so both reject it
//! (`E0107`). The fix is to drop the lifetime, or give the type and its alias one.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

pub trait HasView {
    type View;
}

pub struct ViewOf<Context>(pub core::marker::PhantomData<Context>);

pub type View<Context> = ViewOf<Context>;

#[cgp_fn]
#[use_type(HasView.{open View<'static>})]
pub fn make_view(&self) {
    let _ = View(core::marker::PhantomData);
}

fn main() {}
