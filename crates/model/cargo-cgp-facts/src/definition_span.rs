//! The question of where a definition stands.

use cgp::prelude::*;

use crate::{HasDefIdType, HasSpanType};

/// Finding where a definition stands.
#[cgp_component(DefinitionLocator)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub trait CanLocateDefinition {
    /// The place that the compiler's messages give the definition `item`: for a trait, its header,
    /// without its items.
    fn definition_span(&self, item: DefId) -> Span;
}
