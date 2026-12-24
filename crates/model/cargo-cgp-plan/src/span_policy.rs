//! Which of rustc's spans a reshaped diagnostic keeps, beside its [`ClassPlan`](crate::ClassPlan).

/// Which of rustc's spans a reshaped diagnostic keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanPolicy {
    /// rustc's spans and labels as they are, such as a conflict's two carets.
    Keep,
    /// The primary span alone, without its label, when the diagnostic has one.
    Primary,
    /// The call site of the primary span, when the diagnostic has one, so a caret inside a macro's
    /// expansion moves to the macro's invocation.
    PrimaryCallSite,
    /// The two definitions of a generated name defined twice: the primary span labelled `second`
    /// and the span rustc labels as the earlier definition labelled `first`.
    TwoDefinitions {
        /// The label of the earlier definition.
        first: &'static str,
        /// The label of the primary span, the later definition.
        second: &'static str,
    },
}
