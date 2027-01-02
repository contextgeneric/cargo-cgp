//! The question of which traits a method call can resolve through.

use cgp::prelude::*;

use crate::HasDefIdType;

/// What kind of trait a call resolves through, which decides the class its failure is headed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallTrait {
    /// A CGP consumer trait (`[CGP-E001]`).
    Consumer,
    /// A `#[cgp_fn]` / `#[blanket_trait]` blanket trait (`[CGP-E003]`).
    Blanket,
}

/// Finding the traits that a method call can resolve through.
#[cgp_component(CallTraitFinder)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindCallTraits {
    /// The traits by which a value can have a method named `method`, each with the method that it
    /// declares and its kind: the consumer traits of components first, and then the blanket traits,
    /// as `#[cgp_fn]` writes them. Of each kind, the traits of this crate stand first, in the order
    /// of the source.
    ///
    /// Only a trait of CGP counts, in this crate or another, and only for a method with a receiver.
    /// So `into` has none, although an impl for every type gives it. A blanket trait of CGP's own
    /// crates, such as the cast `CanUpcast`, is left out too.
    fn call_traits(&self, method: &str) -> Vec<(DefId, DefId, CallTrait)>;
}

/// The traits that a call can mean, of the `candidates` that have its method.
///
/// `fits` tells whether the method takes as many arguments as the call gives, and `is_wired`
/// whether the context has wiring for the trait's component. Neither is certain to hold for the
/// right trait, since the call or the wiring can be the mistake. So each one only chooses among
/// several.
///
/// Postcondition: the result has the candidates in their order. If `fits` holds for one of them,
/// it holds for each in the result. If `is_wired` holds for one of those that are left, it holds
/// for each in the result.
pub fn narrow_candidates<Candidate>(
    candidates: Vec<Candidate>,
    fits: impl Fn(&Candidate) -> bool,
    is_wired: impl Fn(&Candidate) -> bool,
) -> Vec<Candidate> {
    keep_if_any(keep_if_any(candidates, fits), is_wired)
}

/// The `candidates` for which `accepts` holds, or all of them where it holds for none.
fn keep_if_any<Candidate>(
    mut candidates: Vec<Candidate>,
    accepts: impl Fn(&Candidate) -> bool,
) -> Vec<Candidate> {
    if candidates.iter().any(&accepts) {
        candidates.retain(accepts);
    }
    candidates
}
