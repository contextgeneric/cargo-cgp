//! The rustc-free model and wording for a module type that a definition does not open
//! (`[CGP-E073]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/module-types.md`.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
use cgp::prelude::*;

use crate::code::MODULE_TYPE_NOT_OPEN;

/// `[CGP-E073]`: a definition uses types of a module that its `#[use_type]` does not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleTypeNotOpen {
    /// The types, each once. There is at least one.
    pub types: Vec<UnopenedType>,
}

/// A type of a module that a definition does not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnopenedType {
    /// The type with its arguments, as `#[use_type]` opens it, such as `Label` or `Tagged<u32>`.
    pub name: String,
    /// The module's trait with its arguments, such as `HasShapeTypes` or `Tags<u8>`.
    pub trait_name: String,
}

/// The coded header that replaces rustc's message for a module type that is not open.
///
/// Precondition: `mistake.types` is not empty.
pub fn plan_module_type_not_open(mistake: &ModuleTypeNotOpen) -> String {
    let (names, traits) = names_and_traits(mistake);
    let (kind, verb) = match names.as_slice() {
        [_] => ("type", "is"),
        _ => ("types", "are"),
    };
    format!(
        "[{MODULE_TYPE_NOT_OPEN}] the module {kind} {} of {} {verb} not open here",
        quoted_list(&names),
        quoted_list(&traits),
    )
}

/// The names of the types, and the traits that declare them, each once.
fn names_and_traits(mistake: &ModuleTypeNotOpen) -> (Vec<String>, Vec<String>) {
    let names = mistake.types.iter().map(|ty| ty.name.clone()).collect();
    let mut traits: Vec<String> = Vec::new();
    for ty in &mistake.types {
        if !traits.contains(&ty.trait_name) {
            traits.push(ty.trait_name.clone());
        }
    }
    (names, traits)
}

/// The `help` that opens the types, with one import for each trait.
pub fn module_type_not_open_help(mistake: &ModuleTypeNotOpen) -> String {
    let (_, traits) = names_and_traits(mistake);
    let imports: Vec<String> = traits
        .iter()
        .map(|trait_name| {
            let of_trait = mistake
                .types
                .iter()
                .filter(|ty| ty.trait_name == *trait_name);
            let opened: Vec<String> = of_trait.map(|ty| format!("open {}", ty.name)).collect();
            format!("{trait_name}.{{{}}}", opened.join(", "))
        })
        .collect();
    let them = if mistake.types.len() == 1 {
        "it"
    } else {
        "them"
    };
    format!(
        "open {them} in the definition's `#[use_type]`, as `#[use_type({})]`",
        imports.join(", ")
    )
}

/// Plans the module types that a definition does not open (`[CGP-E073]`).
#[cgp_impl(new PlanModuleTypeNotOpen)]
impl ClassPlanner<ModuleTypeNotOpen> {
    fn plan_class(&self, class: &ModuleTypeNotOpen) -> ClassPlan {
        ClassPlan {
            header: plan_module_type_not_open(class),
            notes: Vec::new(),
            helps: vec![module_type_not_open_help(class)],
        }
    }

    fn span_policy(&self, _class: &ModuleTypeNotOpen) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
