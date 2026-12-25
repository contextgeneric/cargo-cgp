//! What the anchors read from a diagnostic, and which anchors there are.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.

use rustc_errors::ErrCode;
use rustc_span::Span;

/// What the anchors read from a diagnostic.
pub struct AnchorInput<'d> {
    /// The diagnostic's rustc code.
    pub code: Option<ErrCode>,
    /// The first primary span, the caret a check entry matches.
    pub primary_span: Span,
    /// Every primary span. An anchor that re-anchors a diagnostic onto code it sits inside reads
    /// these alone: a secondary label or a note can point at any code the failure passed through.
    pub primary_spans: &'d [Span],
    /// Every span of the diagnostic, labels and notes included.
    pub spans: Vec<Span>,
    /// The diagnostic's main message. The `#[check_providers]` anchor reads it to tell apart the
    /// entries that share one caret, which rustc's message names one component at a time.
    pub message: Option<&'d str>,
    /// Whether the diagnostic is a shape only the data-call anchor reads: a "no method named"
    /// `E0599`, or an `E0308` on a call's argument.
    pub data_call_only: bool,
}

/// Which anchor an entry of the list is, so the list's order can be stated by name. The variants
/// follow the list's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorKind {
    /// A `check_components!` entry.
    CheckEntry,
    /// A `#[check_providers]` entry.
    ProviderCheck,
    /// A hand-written impl on a context.
    ImplSite,
    /// A wrapper impl on a foreign type that holds the context.
    WrapperChain,
    /// The call-site anchor.
    CallSite,
    /// The use-site anchor by wired component.
    UseSite,
    /// The use-site anchor by consumer trait.
    UseSiteConsumer,
    /// A call through a `#[cgp_auto_dispatch]` trait.
    DispatchCall,
    /// A call to an extensible-data operation.
    DataCall,
    /// A provider trait's method called through the provider's path.
    ProviderCall,
    /// A bound of a generic function the call instantiates.
    BoundCall,
    /// The use-site anchor by blanket trait.
    UseSiteBlanketTrait,
    /// A `Key -> Table` forwarding entry.
    ForwardingEntry,
}
