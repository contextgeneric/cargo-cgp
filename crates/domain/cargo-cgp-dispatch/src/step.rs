//! The step of a dispatch walk that a bound sits directly below.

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
