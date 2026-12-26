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
    /// The type parameter that the type is of, when it is not the definition's own context.
    pub in_context: Option<String>,
}

/// The coded header that replaces rustc's message for a module type that is not open.
///
/// Precondition: `mistake.types` is not empty.
pub fn plan_module_type_not_open(mistake: &ModuleTypeNotOpen) -> String {
    let types = mistake.types.iter();
    let names: Vec<String> = types.clone().map(|ty| ty.name.clone()).collect();
    let traits = each_once(types.map(|ty| ty.trait_name.clone()));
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

/// The items of `items`, each once, in order.
fn each_once<Item: PartialEq>(items: impl Iterator<Item = Item>) -> Vec<Item> {
    let mut found = Vec::new();
    for item in items {
        if !found.contains(&item) {
            found.push(item);
        }
    }
    found
}

/// The import that opens `ty`, after those that open `earlier`. An attribute takes each name once,
/// so a type whose name an earlier one has is renamed, as `open Tagged<u32> as Tagged2`.
fn open_import(ty: &UnopenedType, earlier: &[UnopenedType]) -> String {
    let own_name = |ty: &UnopenedType| ty.name.split('<').next().map(str::to_owned);
    let name = own_name(ty).unwrap_or_default();
    let same_named = earlier
        .iter()
        .filter(|other| own_name(other).as_ref() == Some(&name));
    match same_named.count() {
        0 => format!("open {}", ty.name),
        count => format!("open {} as {name}{}", ty.name, count + 1),
    }
}

/// The `help` that opens the types, with one import for each trait and context.
pub fn module_type_not_open_help(mistake: &ModuleTypeNotOpen) -> String {
    let source = |ty: &UnopenedType| (ty.trait_name.clone(), ty.in_context.clone());
    let sources = each_once(mistake.types.iter().map(source));
    let imports: Vec<String> = sources
        .iter()
        .map(|of| {
            let types = mistake.types.iter().enumerate();
            let opened: Vec<String> = types
                .filter(|(_, ty)| source(ty) == *of)
                .map(|(index, ty)| open_import(ty, &mistake.types[..index]))
                .collect();
            let (trait_name, in_context) = of;
            let context = in_context
                .as_ref()
                .map_or_else(String::new, |context| format!(" in {context}"));
            format!("{trait_name}.{{{}}}{context}", opened.join(", "))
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
