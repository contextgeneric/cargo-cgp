//! What the decision on a module type without its context asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cgp::prelude::*;

/// A path of the program that names an alias, over the context's types.
#[cgp_module(HasAliasUseType)]
#[use_type(HasDefIdType.DefId)]
pub mod alias_use_types {
    use super::HasDefIdType;

    /// A path in a body that names a type alias without arguments.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AliasUse {
        /// The alias.
        pub alias: DefId,
        /// The path by which the program names the alias, such as `Slot`, `super::Slot`, or the
        /// name that an import gives it.
        pub written: String,
        /// The trait impl that the function around the path is an item of. `None` for any other
        /// function.
        pub impl_did: Option<DefId>,
        /// The first type argument that the signature of the function, the type of a constant, or
        /// the header of the impl around it gives an alias of the same module, as the program
        /// writes it. Each stands once, in the order of the source. The parameter that CGP's macros
        /// give the context reads as `Self`.
        pub contexts_around: Vec<String>,
        /// The function-like macro whose call the path stands in, without its path and the `!`,
        /// such as `matches`. The innermost one when several calls hold the path. A call that
        /// writes the whole function does not count.
        pub macro_call: Option<String>,
    }
}

/// Finding the alias that a place names.
#[cgp_component(AliasUseFinder)]
#[prefix(@cargo_cgp.module_types in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasAliasUseType.AliasUse)]
pub trait CanFindAliasUse {
    /// The first path in the bodies of the crate that names a type alias without arguments and
    /// whose name for it is at `caret`. The path can go on after the name, as in `Slot::Inside`.
    ///
    /// The answer reads the program's source alone, so it can be asked while a body is still
    /// checked.
    fn alias_use_at(&self, caret: Span) -> Option<AliasUse>;
}
