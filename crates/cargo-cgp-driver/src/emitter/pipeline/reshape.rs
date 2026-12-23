//! The edits a reshaping stage makes to a diagnostic, as values over the context's span type.

use cgp::prelude::*;

use crate::emitter::pipeline::HasSpanType;

/// The edits of a reshaping stage.
#[cgp_module(HasReshapeType)]
#[use_type(HasSpanType.Span)]
pub mod reshape_types {
    use cargo_cgp_error_processing::{ClassPlan, SpanPolicy};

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
        /// A fix added as a structured suggestion after the plan's helps, boxed since few stages
        /// give one.
        pub fix: Option<Box<Suggestion>>,
    }

    /// The reshape most stages make: `plan` over `span`, without a fix.
    pub fn new_reshape(plan: ClassPlan, span: SpanPolicy) -> Reshape {
        Reshape {
            plan,
            span,
            fix: None,
        }
    }

    /// The reshape that writes `plan` over `span` and then adds `fix`.
    pub fn new_reshape_with_fix(plan: ClassPlan, span: SpanPolicy, fix: Suggestion) -> Reshape {
        Reshape {
            plan,
            span,
            fix: Some(Box::new(fix)),
        }
    }
}
