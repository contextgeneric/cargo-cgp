//! What the stages of the unimported abstract types, the undeclared requirements, and the types
//! that follow from them remember.

use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;

/// An abstract type that a definition uses without importing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbstractTypeUse<DefId> {
    /// The trait that declares the type.
    pub trait_did: DefId,
    /// The impl or trait that the use is in.
    pub item: DefId,
}

/// The memory that [`UnimportedAbstractTypeStage`](crate::UnimportedAbstractTypeStage),
/// [`UndeclaredRequirementStage`](crate::UndeclaredRequirementStage), and
/// [`IllFormedTypeStage`](crate::IllFormedTypeStage) share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnimportedMemory<DefId> {
    /// The uses that a report names.
    pub reported: Vec<AbstractTypeUse<DefId>>,
    /// The impls of the providers with a report, or a dropped error, on a requirement.
    pub requirement_impls: Vec<DefId>,
    /// The uses that the queue of the compiler's analysis reports, collected before any diagnostic
    /// of it is transformed. A requirement that the import satisfies is then left out whichever
    /// error comes first.
    pub collected: Vec<AbstractTypeUse<DefId>>,
    /// The impls of the providers whose requirements the queue has an error on, collected in the
    /// same way. An error that follows from a requirement can come before the one on it.
    pub collected_impls: Vec<DefId>,
}

impl<DefId> Default for UnimportedMemory<DefId> {
    fn default() -> Self {
        Self {
            reported: Vec::new(),
            requirement_impls: Vec::new(),
            collected: Vec::new(),
            collected_impls: Vec::new(),
        }
    }
}

/// A context that holds the memory of the stages.
#[cgp_auto_getter]
#[use_type(HasDefIdType.DefId)]
pub trait HasUnimportedMemory {
    /// The memory.
    fn unimported_memory(&mut self) -> &mut UnimportedMemory<DefId>;
}
