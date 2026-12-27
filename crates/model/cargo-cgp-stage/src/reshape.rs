//! The edits that replace a diagnostic's wording, as values: the reshape of a stage, and the
//! structured suggestion that the pass over unresolved names adds.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

/// The edits of a diagnostic, over the context's span type.
#[cgp_module(HasReshapeType)]
#[use_type(HasSpanType.Span)]
pub mod reshape_types {
    use cargo_cgp_plan::{ClassPlan, SpanPolicy};

    use super::HasSpanType;

    /// A structured suggestion, which an editor or `cargo fix` can apply.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Suggestion {
        /// The message, which the parts' text follows.
        pub message: String,
        /// Each part in source order, as the span it replaces and its new text. A part may keep the
        /// text as it is, since an editor offers a check's fix only on the fix's own spans.
        pub parts: Vec<(Span, String)>,
        /// Whether the fix is the one repair to choose, so an editor or `cargo fix` may apply it.
        pub machine_applicable: bool,
    }

    /// Every edit a reshaping stage makes to its diagnostic, as data: the class's wording and which
    /// of rustc's spans stay. Replacing the header always drops rustc's own notes and suggestions.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Reshape {
        /// The class's wording: the header, notes, and helps that replace rustc's.
        pub plan: ClassPlan,
        /// Which of rustc's spans stay.
        pub span: SpanPolicy,
    }

    /// The reshape that writes `plan` over `span`.
    pub fn new_reshape(plan: ClassPlan, span: SpanPolicy) -> Reshape {
        Reshape { plan, span }
    }
}
