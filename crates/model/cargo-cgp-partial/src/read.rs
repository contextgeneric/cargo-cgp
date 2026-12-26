//! The question of what a partial value holds.

use cargo_cgp_facts::HasTyType;
use cgp::prelude::*;

/// What a partial value holds, over the context's types.
#[cgp_module(HasPartialReadType)]
#[use_type(HasTyType.Ty)]
pub mod partial_read_types {
    use cargo_cgp_facts::HasTyType;

    use crate::{PartialKind, PartialMembers};

    /// A partial value read back from its type.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct PartialRead {
        /// Whether it builds a record or matches an enum, and how it holds an enum's payloads.
        pub kind: PartialKind,
        /// The struct or enum that the value builds or matches.
        pub target: Ty,
        /// Each field of the struct or variant of the enum with its state, in declaration order.
        pub members: PartialMembers,
    }
}

/// Reading a partial value back from its type.
#[cgp_component(PartialReader)]
#[use_type(HasTyType.Ty, HasPartialReadType.PartialRead)]
pub trait CanReadPartial {
    /// What a value of the type `ty` holds, or `None` when `ty` is no builder or extractor that a
    /// derive of CGP's extensible data generates. The target is the program's own type, with the
    /// arguments that `ty` gives it and its lifetimes erased.
    ///
    /// The builder of a struct without fields and the extractor of an enum without variants hold no
    /// member. Such an extractor reads as one that owns its payloads, also when it borrows the
    /// enum, since only a marker would tell.
    fn read_partial(&self, ty: Ty) -> Option<PartialRead>;
}
