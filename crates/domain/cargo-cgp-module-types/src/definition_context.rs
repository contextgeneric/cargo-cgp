//! What the decision on a module type that is not open asks of the compiler about the place.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

/// The type parameters on which the `#[use_type]` of a CGP definition can open a type of a module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionContexts {
    /// The context of the definition: `__Context__`, or the one that the header of a `#[cgp_impl]`
    /// names itself, as `Shop` in `impl<Shop> Greeter for Shop`. `None` for a concrete context.
    pub own: Option<String>,
    /// The other type parameters of the definition's impl, which an import names after an `in`.
    pub others: Vec<String>,
}

/// Reading the contexts of the CGP definition around a place.
#[cgp_component(DefinitionContextReader)]
#[prefix(@cargo_cgp.module_types in DefaultNamespace)]
#[use_type(HasSpanType.Span)]
pub trait CanReadDefinitionContext {
    /// The contexts of the definition whose body holds `caret`. `None` outside the impl of a
    /// `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`.
    ///
    /// The answer reads the program's source alone, so it can be asked while the body is still
    /// checked.
    fn definition_contexts_at(&self, caret: Span) -> Option<DefinitionContexts>;
}
