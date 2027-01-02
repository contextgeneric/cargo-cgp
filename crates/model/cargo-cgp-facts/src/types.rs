//! The abstract types of the values that a decision passes between facts without looking inside.

use cgp::prelude::*;

/// The type of a compiler type: `Ty<'tcx>` on the compiler's context.
#[cgp_type]
#[prefix(@cargo_cgp.facts.types in DefaultNamespace)]
pub trait HasTyType {
    /// A compiler type.
    type Ty: Copy + Eq;
}

/// The type of a definition's identity: `DefId` on the compiler's context.
#[cgp_type]
#[prefix(@cargo_cgp.facts.types in DefaultNamespace)]
pub trait HasDefIdType {
    /// The identity of a definition, such as a struct, a trait, or an impl.
    type DefId: Copy + Eq;
}

/// The type of a source position: `Span` on the compiler's context.
#[cgp_type]
#[prefix(@cargo_cgp.facts.types in DefaultNamespace)]
pub trait HasSpanType {
    /// A source position.
    type Span: Copy;
}

/// The type of a trait reference: `ty::TraitRef<'tcx>` on the compiler's context.
#[cgp_type]
#[prefix(@cargo_cgp.facts.types in DefaultNamespace)]
pub trait HasTraitRefType {
    /// A trait with its arguments, the type that implements it included.
    type TraitRef: Copy;
}

/// The type of a trait obligation: `ty::PolyTraitClause<'tcx>` on the compiler's context.
#[cgp_type]
#[prefix(@cargo_cgp.facts.types in DefaultNamespace)]
pub trait HasObligationType {
    /// A trait reference that must hold, with the lifetimes that it is generic over.
    type Obligation: Copy + Eq;
}
