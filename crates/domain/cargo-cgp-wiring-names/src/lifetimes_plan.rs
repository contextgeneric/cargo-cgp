//! Planning what to do with the errors on a path that leaves out its lifetimes, which the compiler
//! reports before the analysis.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    ClassifyKeyWithoutLifetimes, DerivedComponentName, HasNamesPlanType, NameAction,
    UnresolvedWiringName,
};

/// What to do with the errors on elided lifetimes, over the context's types.
#[cgp_module(HasLifetimesPlanType)]
#[use_type(HasDefIdType.DefId, HasNamesPlanType.{open NameAction})]
pub mod lifetimes_plan_types {
    use super::{Claim, HasDefIdType, HasNamesPlanType, NameAction};

    /// What to do with each `E0726`, and the headers that the reports are on.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ElidedLifetimesPlan {
        /// The action for each error, in the order given. `None` leaves it as the compiler wrote
        /// it, and a `Claim::Drop` repeats an earlier one on the same header.
        pub actions: Vec<Option<Claim<NameAction>>>,
        /// The impls of the headers that are reported. The analysis can report the derived name of
        /// one again, as a struct without its other arguments or as another struct than the key.
        pub reported_headers: Vec<DefId>,
    }
}

/// The action for each `E0726` "implicit elided lifetime not allowed here", by its place, in the
/// order given: the report on a provider header whose derived key takes lifetimes
/// ([`ClassifyKeyWithoutLifetimes`]), once for each header, and `None` for any other.
#[cgp_fn]
#[uses(ClassifyKeyWithoutLifetimes)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasNamesPlanType.{open NameAction},
    HasLifetimesPlanType.{open ElidedLifetimesPlan},
)]
pub fn plan_elided_lifetimes(&self, places: &[Span]) -> ElidedLifetimesPlan {
    let mut reported_headers: Vec<DefId> = Vec::new();
    let mut actions: Vec<Option<Claim<NameAction>>> = Vec::new();
    for place in places {
        let found: Option<(DefId, DerivedComponentName, Option<Suggestion>)> =
            self.classify_key_without_lifetimes(*place);
        actions.push(found.map(|(header, mistake, fix)| {
            if reported_headers.contains(&header) {
                return Claim::Drop;
            }
            reported_headers.push(header);
            let mistake = UnresolvedWiringName::DerivedComponentName(mistake);
            Claim::Take(Self::new_name_action(mistake, fix))
        }));
    }
    ElidedLifetimesPlan {
        actions,
        reported_headers,
    }
}
