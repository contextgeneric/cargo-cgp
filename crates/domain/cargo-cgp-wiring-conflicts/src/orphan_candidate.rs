//! What the decision on an orphan-rule error asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::OrphanTrigger;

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
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasOrphanCandidateType.OrphanCandidate)]
pub trait CanListOrphanCandidates {
    /// Every local impl of a foreign namespace-lookup trait for a foreign key, with no local type
    /// among the trait's arguments, whether a macro generated the impl or the program wrote it. An
    /// impl for a bare type parameter registers no key, so it is left out. The impls stand in the
    /// order of the crate's items.
    ///
    /// A type counts as local as the orphan rule has it: one that this crate defines, or the object
    /// of a trait of this crate, also behind references, `Box`, and `Pin`. An associated type
    /// counts as foreign, so the list can hold a legal impl whose key or argument is one that
    /// stands for a local type. The rule also rejects an impl that names a parameter of its own
    /// before its local argument, as in `impl<T> DefaultImpls1<T, Own> for u8`, and the list lacks
    /// that one.
    fn orphan_candidates(&self) -> Vec<OrphanCandidate>;
}

/// Telling which construct registered an entry.
#[cgp_component(OrphanTriggerReader)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadOrphanTrigger {
    /// The construct that generated the impl `impl_did`. An impl that no construct generated reads
    /// as a registration.
    fn orphan_trigger(&self, impl_did: DefId) -> OrphanTrigger;
}

/// Recognizing the source that a CGP macro generated.
#[cgp_component(CgpMacroSpanRecognizer)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasSpanType.Span)]
pub trait CanRecognizeCgpMacroSpan {
    /// Whether `span` comes from the expansion of a macro of CGP's whose name starts with `cgp_`,
    /// as each that registers into a namespace does. A renaming import changes nothing, and a
    /// program's own macro of a similar name does not count.
    fn is_from_cgp_macro(&self, span: Span) -> bool;
}
