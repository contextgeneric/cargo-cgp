//! The unmet `DelegateComponent` lookups on the context, and the tables its entries forward to.

use cgp::prelude::*;

/// Finding the entry that a context's wiring lacks.
#[cgp_module(CanFindMissingWiring)]
#[use_type(
    HasObligationType.Obligation,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
)]
#[uses(
    CanJudgeObligation,
    CanReadImplObligations,
    CanCheckHolds,
    CanRecognizeTableLookup,
    CanTrimOpenLookup
)]
pub mod find_missing_wiring {
    use cargo_cgp_facts::{
        BoundParts, CanCheckHolds, CanReadImplObligations, HasBoundPartsType, HasDefIdType,
        HasObligationType, HasTyType,
    };
    use cargo_cgp_walk::{CanRecognizeTableLookup, CanTrimOpenLookup};

    use crate::resolve::walk::CanJudgeObligation;

    /// The unmet `DelegateComponent` lookups on *another* table that the context's own entry for
    /// `pred`'s key forwards to, the `where Table: DelegateComponent<Key>` bound a `Key -> Table`
    /// entry generates. Empty when the context has no such entry, so its missing wiring stands.
    pub fn delegated_table_lookups(&self, pred: Obligation, context: Ty) -> Vec<Obligation> {
        let Some(children) = self.impl_obligations(pred) else {
            return Vec::new();
        };
        children
            .into_iter()
            .filter(|child| {
                let asked = self.asked_parts(*child);
                self.is_table_lookup(asked.trait_did)
                    && asked.owner != context
                    && !self.holds(*child)
            })
            .collect()
    }

    /// The unmet `DelegateComponent` obligation to report when `pred` is one **on the context**, by
    /// the key that the program can write an entry for (`trim_open_lookup`), or `None` when `pred`
    /// is not one.
    pub fn missing_context_wiring(&self, pred: Obligation, context: Ty) -> Option<Obligation> {
        let asked = self.asked_parts(pred);
        (self.is_table_lookup(asked.trait_did) && asked.owner == context)
            .then(|| self.trim_open_lookup(pred))
    }
}
