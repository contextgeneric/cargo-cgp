//! What the step after the stages makes of a diagnostic, as the emitter's final tail takes it.

use cargo_cgp_diagnosis_plan::PendingNote;
use cargo_cgp_leaf::Resolved;

/// What the resolver's step made of a diagnostic that no stage claimed.
pub enum Resolution {
    /// The diagnostic only restates a mistake that another one reports: a misused `#[cgp_impl]`
    /// header, which a stage explains, a data derive that rejected its enum, or a type that does
    /// not resolve.
    Drop,
    /// A resolved failure: the diagnostic now carries the plan's header and helps.
    Resolved(Box<ResolvedFailure>),
    /// The resolver declined.
    Declined {
        /// Whether the text fallback changed the diagnostic.
        rewritten: bool,
    },
}

/// A failure the resolver traced, with what the emitter's final tail needs from it.
pub struct ResolvedFailure {
    /// The traced root causes and their chains.
    pub resolved: Resolved,
    /// The span-independent signature of the cause, for the de-duplication ledger.
    pub cause_signature: String,
    /// What the transform left for the final tail.
    pub transformed: TransformedResolution,
}

/// What the wording of a failure leaves for the rest of the transform: the note the flush renders,
/// the class headline the de-duplication ledger records, and whether the block may coalesce with
/// others sharing its cause.
pub struct TransformedResolution {
    /// The `root cause:` note, rendered at the flush.
    pub note: PendingNote,
    /// The class headline, and the provider form a declined re-report may carry instead.
    pub headers: Vec<String>,
    /// Whether the block may coalesce at the flush with others sharing its root cause.
    pub coalesces: bool,
}
