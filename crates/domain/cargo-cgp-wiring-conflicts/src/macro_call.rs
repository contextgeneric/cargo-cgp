//! Telling apart what two calls of one macro write.

use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cgp::prelude::*;

/// Telling whether an impl and a place come from one macro call.
#[cgp_component(MacroCallComparer)]
#[prefix(@cargo_cgp.wiring_conflicts in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub trait CanCompareMacroCalls {
    /// Whether the place that the impl `impl_did` is spanned on comes from the same macro call as
    /// `span`, or from none as `span` does.
    ///
    /// The calls of one macro write their impls at one place, which the bytes do not tell apart.
    /// The caret of an error on an impl comes from the call that wrote the impl. A place on an
    /// argument of a call comes from the code that wrote the argument.
    fn is_of_same_call(&self, impl_did: DefId, span: Span) -> bool;
}
