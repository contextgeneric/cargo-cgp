//! The questions of which field a getter reads by value, and of what can be done with its type.

use cargo_cgp_facts::{HasObligationType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

/// How a getter makes a value of its own out of a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnedGetter {
    /// It copies the field, as a bare owned `#[implicit]` argument does.
    Copy,
    /// It clones the field, as `#[implicit(CloneField)]` does.
    Clone,
}

/// The read of a field by value, over the context's types.
#[cgp_module(HasOwnedReadType)]
#[use_type(HasTyType.Ty)]
pub mod owned_read_types {
    use cargo_cgp_facts::HasTyType;

    use super::OwnedGetter;

    /// An obligation `CopyField<UseContext>: ValueGetter<Context, Tag>`, or one on `CloneField`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct OwnedRead {
        /// What the getter does with the field.
        pub getter: OwnedGetter,
        /// The type that the field is read on, `Context`, with its lifetimes erased.
        pub context: Ty,
        /// The tag of the field, `Tag`.
        pub tag: Ty,
    }
}

/// Reading the obligation of a getter that an owned `#[implicit]` argument uses.
#[cgp_component(OwnedReadReader)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasOwnedReadType.OwnedRead)]
pub trait CanReadOwnedRead {
    /// The parts of `obligation` when it is CGP's `ValueGetter` on CGP's `CopyField` or
    /// `CloneField` over `UseContext`, or `None` for any other obligation.
    ///
    /// A getter over another getter, such as `CopyField<UseField<Tag>>`, gives `None`. It can read
    /// another field than the one that its own tag names.
    fn owned_read(&self, obligation: TraitRef) -> Option<OwnedRead>;
}

/// Reading the type that a requirement asks to be `Copy`.
#[cgp_component(CopiedTypeReader)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasObligationType.Obligation, HasTyType.Ty)]
pub trait CanReadCopiedType {
    /// The type that `clause` requires to be `Copy`, or `None` when it is a requirement of another
    /// trait.
    ///
    /// An associated type stands for the type that it resolves to, and there is no answer when the
    /// program does not settle it. One inside another type, such as a `Vec`, stays as it is. There
    /// is no answer either when the type holds a type parameter. A type that a call leaves open is
    /// an answer.
    ///
    /// Precondition: the type of `clause` holds no lifetime that a `for<'a>` around it introduces.
    fn copied_type(&self, clause: Obligation) -> Option<Ty>;
}

/// Checking whether a type can be cloned.
#[cgp_component(CloneChecker)]
#[prefix(@cargo_cgp.fields in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckClone {
    /// Whether the impls of the program, of its dependencies, and of the compiler itself make `ty`
    /// implement `Clone`. A type parameter does not, since no bound counts. Lifetimes are left out
    /// of the answer, as [`CanCheckHolds`](cargo_cgp_facts::CanCheckHolds) leaves them out.
    fn is_clone(&self, ty: Ty) -> bool;
}
