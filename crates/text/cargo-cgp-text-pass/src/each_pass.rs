//! The composition of a type-level list of passes.

use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

use crate::text_pass::{TextPass, TextPassComponent};

/// The provider that runs every pass of a type-level list, each on the text that the one before it
/// left.
///
/// Property: for all lists, `recover_text` returns `Some` exactly when a pass did, and then the
///   text that the last such pass returned.
pub struct EachPass<Passes>(pub PhantomData<Passes>);

#[cgp_impl(EachPass<Nil>)]
impl TextPass {
    fn recover_text(&self, _text: &str) -> Option<String> {
        None
    }
}

#[cgp_impl(EachPass<Cons<Head, Tail>>)]
#[use_provider(Head: TextPass)]
#[use_provider(EachPass<Tail>: TextPass)]
impl<Head, Tail> TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        let recovered = Head::recover_text(self, text);
        let rest = EachPass::<Tail>::recover_text(self, recovered.as_deref().unwrap_or(text));
        rest.or(recovered)
    }
}
