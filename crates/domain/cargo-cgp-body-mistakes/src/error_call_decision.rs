//! Deciding what a call that raises or wraps an error needs (`[CGP-E081]` and `[CGP-E082]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/body-mistakes.md`.

use cargo_cgp_facts::{CanNameItem, CanRecognizeMacroImpl, HasSpanType};
use cgp::prelude::*;

use crate::{
    BodySite, CanListErrorCalls, CanReadMatchedError, DescribeSource, DescribeUndeclaredSource,
    ErrorCall, ErrorCallKind, HasBodySiteType, HasErrorBodyTypes, IsContextError, UntypedRaise,
    WrapForeignError,
};

/// The untyped `.raise_error()` or `.raise_and_wrap_error()` at `caret` whose source type nothing
/// declares, or `None` when the error is about something else.
///
/// The function is the one that holds the call through any closure, since its attribute lists the
/// sources. The source is left out when it cannot be read.
#[cgp_fn]
#[uses(
    HostErrorCallAt,
    CanNameItem,
    CanReadMatchedError,
    DescribeUndeclaredSource
)]
#[use_type(
    HasSpanType.Span,
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open ErrorCall},
)]
pub fn classify_untyped_raise(&self, caret: Span) -> Option<UntypedRaise> {
    let raises = [
        ErrorCallKind::UntypedRaise,
        ErrorCallKind::UntypedRaiseAndWrap,
    ];
    let call: ErrorCall = self.host_error_call_at(caret, &raises)?;
    let site: BodySite = call.site;
    Some(UntypedRaise {
        function: self.item_name(site.function),
        source: self
            .matched_error(call.call)
            .map(|source| self.describe_undeclared_source(source, site)),
        wraps: call.kind == ErrorCallKind::UntypedRaiseAndWrap,
    })
}

/// The `.wrap_error()` at `caret` on a `Result` with a foreign error, or `None` when the error is
/// about something else.
///
/// `None` too when the error type of the `Result` cannot be read, or is [the
/// context's](IsContextError) already. `.wrap_error()` takes such a `Result`, so the mismatch is
/// then another one.
#[cgp_fn]
#[uses(HostErrorCallAt, CanReadMatchedError, IsContextError, DescribeSource)]
#[use_type(
    HasSpanType.Span,
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open ErrorCall},
)]
pub fn classify_wrap_foreign_error(&self, caret: Span) -> Option<WrapForeignError> {
    let call: ErrorCall = self.host_error_call_at(caret, &[ErrorCallKind::Wrap])?;
    let site: BodySite = call.site;
    let source = self.matched_error(call.call)?;
    if self.is_context_error(source, site.impl_did?) {
        return None;
    }
    Some(WrapForeignError {
        source: self.describe_source(source, site),
    })
}

/// The call of one of `kinds` that a caret at `caret` is about, or `None` when it stands outside
/// the impl of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`.
///
/// The shortest of the calls at `caret` counts, since the calls of a chain overlap, and of several
/// with one length the first. That call alone decides, so there is none when it stands elsewhere,
/// whatever the others are.
#[cgp_fn]
#[uses(CanListErrorCalls, CanRecognizeMacroImpl)]
#[use_type(
    HasSpanType.Span,
    HasBodySiteType.{open BodySite},
    HasErrorBodyTypes.{open ErrorCall},
)]
pub fn host_error_call_at(&self, caret: Span, kinds: &[ErrorCallKind]) -> Option<ErrorCall> {
    let calls: Vec<ErrorCall> = self.error_calls_at(caret);
    // Of several calls with the least length, `min_by_key` gives the first.
    let call = calls
        .into_iter()
        .filter(|call| kinds.contains(&call.kind))
        .min_by_key(|call| call.length)?;
    let site: BodySite = call.site;
    self.is_definition_impl(site.impl_did?).then_some(call)
}
