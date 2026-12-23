//! The edits a reshaping stage makes to a diagnostic, as a value.

use cargo_cgp_error_processing::{ClassPlan, SpanPolicy};

use crate::detect::NameFix;

/// Every edit a reshaping stage makes to its diagnostic, as data: the class's wording and which of
/// rustc's spans stay. Replacing the header always drops rustc's own notes and suggestions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reshape {
    /// The class's wording: the header, notes, and helps that replace rustc's.
    pub plan: ClassPlan,
    /// Which of rustc's spans stay.
    pub span: SpanPolicy,
    /// A fix added as a structured suggestion after the plan's helps, boxed since few stages
    /// give one.
    pub fix: Option<Box<NameFix>>,
}

impl Reshape {
    /// The reshape most stages make: `plan` over `span`, without a fix.
    pub fn new(plan: ClassPlan, span: SpanPolicy) -> Self {
        Self {
            plan,
            span,
            fix: None,
        }
    }

    /// This reshape with `fix` added as a structured suggestion.
    pub fn with_fix(self, fix: Option<NameFix>) -> Self {
        Self {
            fix: fix.map(Box::new),
            ..self
        }
    }
}
