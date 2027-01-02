//! The question of which entry would answer a look-up whose key a call leaves open.

use cargo_cgp_facts::HasObligationType;
use cgp::prelude::*;

/// Cutting the open end off the path that a look-up is by.
#[cgp_component(OpenLookupTrimmer)]
#[use_type(HasObligationType.Obligation)]
pub trait CanTrimOpenLookup {
    /// The look-up `lookup` by a key that the program can write an entry for. When its key is a
    /// path that ends in types which the call leaves open, as a whole or in part, that is the path
    /// before them, since an entry there answers for each of those types. Otherwise it is `lookup`
    /// itself.
    ///
    /// It is `lookup` itself also when some entry could answer it for one type and not for another.
    /// The shorter path would then name an entry as missing that is there.
    ///
    /// Precondition: `lookup` is a look-up in a table, as
    /// [`CanRecognizeTableLookup`](cargo_cgp_facts::CanRecognizeTableLookup) tells it.
    fn trim_open_lookup(&self, lookup: Obligation) -> Obligation;
}
