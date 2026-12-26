//! What the decision on a module type that is not open asks of the compiler about the place.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

/// Reading the context of the CGP definition around a place.
#[cgp_component(DefinitionContextReader)]
#[use_type(HasSpanType.Span)]
pub trait CanReadDefinitionContext {
    /// The name of the type parameter that is the context of the definition whose body holds
    /// `caret`: `__Context__`, or the one that the header of a `#[cgp_impl]` names itself, as
    /// `Shop` in `impl<Shop> Greeter for Shop`. `None` outside the impl of a `#[cgp_fn]`, a
    /// `#[cgp_impl]`, or a `#[cgp_module]`, and in one for a concrete context.
    ///
    /// The answer reads the program's source alone, so it can be asked while the body is still
    /// checked.
    fn definition_context_at(&self, caret: Span) -> Option<String>;
}
