//! What the context of a message has, and how the tool's own context builds one for a diagnostic.

use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;

/// A context that knows the type names that name more than one item in the build, whose paths keep
/// their qualifier. The names outlive a message, so its context may borrow them, which an implicit
/// argument cannot read.
pub trait HasAmbiguousNames {
    /// The names.
    fn ambiguous_names(&self) -> &AmbiguousNames;
}

/// Building the context over which the messages of one diagnostic are post-processed.
#[cgp_component(MessageCxBuilder)]
pub trait HasMessageCx<'a> {
    /// The context, which every message of the diagnostic shares.
    type MessageCx;

    /// The context for a diagnostic of `origin`. `has_field_impls` says whether the diagnostic
    /// shows the program's context implementing `HasField` for a field, which the caller reads off
    /// the whole diagnostic.
    fn message_cx(&'a self, origin: Origin, has_field_impls: bool) -> Self::MessageCx;
}
