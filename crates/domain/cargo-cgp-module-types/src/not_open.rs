//! The rustc-free model and wording for a module type that a definition does not open
//! (`[CGP-E073]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/module-types.md`.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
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

/// Plans the module types that a definition does not open (`[CGP-E073]`).
///
/// Precondition: `types` of the class is not empty.
#[cgp_impl(new PlanModuleTypeNotOpen)]
#[default_impl(ModuleTypeNotOpen in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ModuleTypeNotOpen> {
    fn plan_class(&self, mistake: &ModuleTypeNotOpen) -> ClassPlan {
        let types = mistake.types.iter();
        let names: Vec<String> = types.clone().map(|ty| ty.name.clone()).collect();
        let traits = each_once(types.map(|ty| ty.trait_name.clone()));
        let (kind, verb) = match names.as_slice() {
            [_] => ("type", "is"),
            _ => ("types", "are"),
        };
        ClassPlan {
            header: format!(
                "[{MODULE_TYPE_NOT_OPEN}] the module {kind} {} of {} {verb} not open here",
                quoted_list(&names),
                quoted_list(&traits),
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ModuleTypeNotOpen) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with module types that a definition does not open: the import that opens them, with one
/// part for each trait and context.
#[cgp_impl(new HelpModuleTypeNotOpen)]
#[default_impl(ModuleTypeNotOpen in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ModuleTypeNotOpen> {
    fn class_helps(&self, mistake: &ModuleTypeNotOpen) -> Vec<String> {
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
        vec![format!(
            "open {them} in the definition's `#[use_type]`, as `#[use_type({})]`",
            imports.join(", ")
        )]
    }
}
