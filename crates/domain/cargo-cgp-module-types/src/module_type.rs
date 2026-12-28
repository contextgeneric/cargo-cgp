//! What the tool asks of the compiler about the types of a `#[cgp_module]`.
//!
//! `#[cgp_module]` writes a struct or an enum `Amount` of the module `transfers` that holds an
//! abstract type as three items: an inner one, `transfers_types::Amount<Quantity>`, which stands in
//! a module inside the program's, an alias `Amount<Context>` of it, and, for a public type, an
//! associated type `Amount` of the module's trait.

use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;

/// A public struct or enum of a `#[cgp_module]` that has an inner item, by the names that the
/// compiler's messages give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleType {
    /// The type's name in the module, such as `Amount`.
    pub name: String,
    /// The name of the module, such as `transfers`. Whatever the module exports, the module around
    /// it exports too.
    pub module_name: String,
    /// The path of the module's trait, whose associated type `name` is, without generic arguments,
    /// such as `transfers::Transfers`.
    pub trait_path: String,
    /// The path of the inner item, without generic arguments, such as
    /// `transfers::transfers_types::Amount`.
    pub inner_path: String,
}

/// The alias that `#[cgp_module]` writes for a type of the module, which takes the context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleAlias {
    /// The type's name in the module, such as `Amount`.
    pub name: String,
    /// The number of type and const parameters that the alias takes after its context: those of the
    /// module's `#[generics]` and the type's own, those with a default included.
    pub params_after_context: usize,
}

/// Listing the types of every module.
#[cgp_component(ModuleTypeLister)]
#[prefix(@cargo_cgp.module_types in DefaultNamespace)]
pub trait CanListModuleTypes {
    /// The public structs and enums with an inner item, of every `#[cgp_module]` that the program
    /// can reach, one of another crate included. A type that holds no abstract type is left out,
    /// since the macro leaves it in the program's module, and so are a private type and a type
    /// alias of the module.
    ///
    /// Precondition: the compiler is at an error that names a type, so it has worked out the
    /// shortest paths.
    fn module_types(&self) -> Vec<ModuleType>;
}

/// Recognizing the alias of a type of a module.
#[cgp_component(ModuleAliasReader)]
#[prefix(@cargo_cgp.module_types in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadModuleAlias {
    /// The module type that `item` is the alias of, a private one and a type alias of the module
    /// included. `None` for any other item, as for an alias that the program writes itself over an
    /// abstract type.
    ///
    /// Precondition: name resolution is over.
    fn module_alias(&self, item: DefId) -> Option<ModuleAlias>;
}
