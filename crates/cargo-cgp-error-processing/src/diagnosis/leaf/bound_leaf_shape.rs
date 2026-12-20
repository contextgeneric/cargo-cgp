//! The shape of an ordinary unmet bound, decided over facts the driver reads from the compiler, so
//! the decision is tested without one.

/// The step of a `#[cgp_auto_dispatch]` trait's walk directly above an ordinary bound, when the
/// bound is that step's own: the variant's payload lacks the dispatched trait. A
/// `#[derive_dispatch]` walk puts a provider hop below its step, so it never sets this fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchStep {
    /// The variant the step dispatches to, e.g. `Square`.
    pub variant: String,
    /// What the variant holds.
    pub payload: DispatchPayload,
}

/// What a dispatched variant holds: a payload type, or nothing, which the walk reads as `Nil`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchPayload {
    /// A payload type, such as `Square` in `Square(Square)`.
    Type,
    /// No field, as in `Empty`, whose payload is `Nil`.
    Nil,
}

/// What the driver reads about an ordinary bound and the hop above it, each by `DefId`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundLeafFacts {
    /// The dispatch step whose own bound this is, if any.
    pub dispatch_step: Option<DispatchStep>,
    /// Whether the bound's trait is `cgp-base-types`' `ErrorImplKind` and the hop above is an
    /// `ErrorRaiser` obligation: a source error the raiser dispatches on a kind it lacks.
    pub error_kind_under_raiser: bool,
}

/// Which leaf an ordinary unmet bound is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundLeafShape {
    /// `[CGP-E130]`: a payload without the dispatched trait.
    PayloadWithoutTrait {
        /// The variant that holds the payload.
        variant: String,
    },
    /// `[CGP-E130]`: a fieldless variant, whose `Nil` lacks the dispatched trait.
    FieldlessVariant {
        /// The fieldless variant.
        variant: String,
    },
    /// `[CGP-E132]`: a source error that an error raiser needs an error kind of, which it lacks.
    SourceWithoutErrorKind,
    /// `[CGP-E117]`: any other ordinary bound.
    Ordinary,
}

/// The shape of an ordinary unmet bound.
///
/// Postcondition: a dispatch step decides the shape by its payload, `PayloadWithoutTrait` for a
/// payload type and `FieldlessVariant` for `Nil`, each naming the step's variant; without one, an
/// error kind under a raiser gives `SourceWithoutErrorKind`, and otherwise the shape is
/// `Ordinary`.
pub fn bound_leaf_shape(facts: BoundLeafFacts) -> BoundLeafShape {
    match facts.dispatch_step {
        Some(DispatchStep {
            variant,
            payload: DispatchPayload::Type,
        }) => BoundLeafShape::PayloadWithoutTrait { variant },
        Some(DispatchStep {
            variant,
            payload: DispatchPayload::Nil,
        }) => BoundLeafShape::FieldlessVariant { variant },
        None if facts.error_kind_under_raiser => BoundLeafShape::SourceWithoutErrorKind,
        None => BoundLeafShape::Ordinary,
    }
}
