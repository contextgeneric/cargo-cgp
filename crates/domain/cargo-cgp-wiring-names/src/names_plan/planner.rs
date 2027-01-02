//! What the names of one plan share: the answers that several need, and what was seen so far.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_stage::UnprovableRequirement;
use cgp::prelude::*;

use crate::{CanFindNamedDefinitions, Component, HasComponentType, HasShortNameType, ShortName};

/// What the names of one plan share, over the context's types.
#[cgp_module(HasNamesPlannerType)]
#[use_type(HasComponentType.{open Component}, HasShortNameType.{open ShortName})]
pub mod names_planner_types {
    use super::{Component, HasComponentType, HasShortNameType, ShortName, UnprovableRequirement};

    /// The answers that several names need, each asked once, and what the plan has seen so far.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NamesPlanner {
        /// The providers of `#[cgp_impl]` headers that are declared nowhere.
        pub undeclared_in_cgp_impl: Vec<String>,
        /// Whether a type of each name asked about is declared.
        pub declared: Vec<(String, bool)>,
        /// The components of the program, once a name needed them.
        pub components: Option<Vec<Component>>,
        /// The short names of the program, once a `type` statement needed them.
        pub short_names: Option<Vec<ShortName>>,
        /// The requirements that the entries leave unprovable.
        pub overflow_requirements: Vec<UnprovableRequirement>,
        /// The types in paths that are reported, apart from the keys of `type` statements.
        pub reported_in_paths: Vec<String>,
    }

    /// The planner of a plan that has seen nothing.
    pub fn new_names_planner() -> NamesPlanner {
        NamesPlanner {
            undeclared_in_cgp_impl: Vec::new(),
            declared: Vec::new(),
            components: None,
            short_names: None,
            overflow_requirements: Vec::new(),
            reported_in_paths: Vec::new(),
        }
    }
}

/// Whether a type of `name` is declared where the crate could import it from, asked once for each
/// name and remembered in `planner`.
#[cgp_fn]
#[uses(CanFindNamedDefinitions)]
#[use_type(HasNamesPlannerType.{open NamesPlanner})]
pub fn is_name_declared(&self, planner: &mut NamesPlanner, name: &str) -> bool {
    if let Some((_, declared)) = planner.declared.iter().find(|(known, _)| known == name) {
        return *declared;
    }
    let declared = self.is_type_declared(name);
    planner.declared.push((name.to_owned(), declared));
    declared
}
