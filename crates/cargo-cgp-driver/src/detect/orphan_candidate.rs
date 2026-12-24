//! What the decision on an orphan-rule error asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_wiring_conflicts::OrphanTrigger;
use cgp::prelude::*;

/// The registration that an orphan-rule error may be about, over the context's types.
#[cgp_module(HasOrphanCandidateType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod orphan_candidate_types {
    use cargo_cgp_byte_range::ByteRange;

    use super::{HasDefIdType, HasTyType};

    /// One local impl of a foreign namespace-lookup trait for a foreign key.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct OrphanCandidate {
        /// The impl.
        pub impl_did: DefId,
        /// The namespace-lookup trait.
        pub trait_did: DefId,
        /// The key, which the trait is implemented for.
        pub key: Ty,
        /// The bytes of the source that the impl is spanned on.
        pub range: ByteRange,
    }
}

/// Listing the registrations that the orphan rule rejects.
#[cgp_component(OrphanCandidateLister)]
#[use_type(HasOrphanCandidateType.OrphanCandidate)]
pub trait CanListOrphanCandidates {
    /// Every local impl of a foreign namespace-lookup trait for a foreign key, with no local type
    /// among the trait's arguments. These are exactly the impls the orphan rule rejects for a
    /// namespace registration, whichever construct generated them.
    fn orphan_candidates(&self) -> Vec<OrphanCandidate>;
}

/// Telling which construct registered an entry.
#[cgp_component(OrphanTriggerReader)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadOrphanTrigger {
    /// The construct that generated the impl `impl_did`. An impl that no construct generated reads
    /// as a registration.
    fn orphan_trigger(&self, impl_did: DefId) -> OrphanTrigger;
}

/// Recognizing the source that a CGP macro generated.
#[cgp_component(CgpMacroSpanRecognizer)]
#[use_type(HasSpanType.Span)]
pub trait CanRecognizeCgpMacroSpan {
    /// Whether `span` comes from the expansion of a macro of CGP's whose name starts with `cgp_`,
    /// as each that registers into a namespace does. A renaming import changes nothing, and a
    /// program's own macro of a similar name does not count.
    fn is_from_cgp_macro(&self, span: Span) -> bool;
}
