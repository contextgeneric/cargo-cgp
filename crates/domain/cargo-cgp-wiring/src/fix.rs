//! The facts that causes in a context's wiring or a provider's table carry for their `help`s alone,
//! which are not part of a cause's identity.

use crate::{KeySegment, RoutingHint};

/// What a `help` names for a [`MissingWiring`](crate::MissingWiring). It is carried for the `help`
/// and is not part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct MissingWiringFix {
    /// A key the context wires that is a likely slip of the missing one (`similar_key` in
    /// `cargo-cgp-similar`).
    pub similar: Option<String>,
    /// The statement the context's wiring lacks when no lookup reaches the entries it wires for the
    /// component ([`routing_hint`](fn@crate::routing_hint)).
    pub routing: Option<RoutingHint>,
}

/// What a `help` names for a [`MissingRedirectWiring`](crate::MissingRedirectWiring). It is carried
/// for the `help` and is not part of the leaf's identity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct MissingRedirectWiringFix {
    /// A key the context wires that is a likely slip of the missing path (`similar_key` in
    /// `cargo-cgp-similar`), such as `@App.GreeterComponent` for `@app.GreeterComponent`.
    pub similar: Option<String>,
    /// The generic key the near miss should be written as, when it lacks a segment for one of its
    /// component's parameters ([`key_segment_fix`](fn@crate::key_segment_fix)), for a
    /// `help` in place of the near miss's.
    pub segment: Option<KeySegment>,
    /// The fieldless variant whose `Nil` payload a dispatch step looks up at the path.
    pub nil_payload: NilPayloadFix,
}

/// The fieldless variant whose payload a dispatch step looks up at a missing redirect path that
/// ends in `Nil`, for the `help` of a [`MissingRedirectWiringFix`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct NilPayloadFix {
    /// Whether the path's last segment is `Nil`, read when the leaf is classified.
    pub nil_key: bool,
    /// The fieldless variant whose dispatch step the path is below, e.g. `Empty`.
    pub variant: Option<String>,
}
