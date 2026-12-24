//! The kinds of trait that a method call resolves through.

/// What kind of trait a call resolves through, which decides the class its failure is headed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallTrait {
    /// A CGP consumer trait (`[CGP-E001]`).
    Consumer,
    /// A `#[cgp_fn]` / `#[blanket_trait]` blanket trait (`[CGP-E003]`).
    Blanket,
}
