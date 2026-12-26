//! Deciding which types of a module a definition does not open (`[CGP-E073]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/module-types.md`.

use cargo_cgp_facts::HasSpanType;
use cgp::prelude::*;

use crate::type_text::{Mention, has_name, qualifying_types, read_type};
use crate::{
    CanListModuleTypes, CanReadDefinitionContext, DefinitionContexts, ModuleType,
    ModuleTypeNotOpen, UnopenedType,
};

/// The module types whose opening makes the types `expected` and `found` one, in the CGP definition
/// whose body holds `caret`, or `None` when the two differ in another way.
///
/// Each text is a type as the compiler prints it. A place counts where one has the associated type
/// of a module's trait on a context of the definition, and the other the hidden item behind it.
///
/// Postcondition: `Some` only when the two are equal apart from such places, and each hidden item
/// is one of the same context: its arguments name that context, and no associated type of another.
/// So a hidden item over concrete types alone gives `None`, since they can come from another
/// context.
#[cgp_fn]
#[uses(CanReadDefinitionContext, CanListModuleTypes)]
#[use_type(HasSpanType.Span)]
pub fn classify_module_type_not_open(
    &self,
    caret: Span,
    expected: &str,
    found: &str,
) -> Option<ModuleTypeNotOpen> {
    let contexts = self.definition_contexts_at(caret)?;
    let module_types = self.module_types();
    let [expected, found] = [expected, found].map(|text| read_type(text, &module_types));
    if expected.between != found.between {
        return None;
    }
    let mut types: Vec<UnopenedType> = Vec::new();
    for (&(index, one), &(other_index, other)) in expected.mentions.iter().zip(&found.mentions) {
        if index != other_index {
            return None;
        }
        let unopened = match (one, other) {
            (projection @ Mention::Projection { .. }, Mention::Hidden { args })
            | (Mention::Hidden { args }, projection @ Mention::Projection { .. }) => {
                unopened_type(&contexts, projection, args, index, &module_types)?
            }
            _ if one == other => continue,
            _ => return None,
        };
        if !types.contains(&unopened) {
            types.push(unopened);
        }
    }
    (!types.is_empty()).then_some(ModuleTypeNotOpen { types })
}

/// The type at `index` of `module_types`, whose associated type is `projection` and whose hidden
/// item has the arguments `hidden_args`, when both are of one of the `contexts`.
fn unopened_type(
    contexts: &DefinitionContexts,
    projection: Mention<'_>,
    hidden_args: &str,
    index: usize,
    module_types: &[ModuleType],
) -> Option<UnopenedType> {
    let Mention::Projection {
        context,
        trait_args,
        args,
    } = projection
    else {
        return None;
    };
    let own = contexts.own.as_deref();
    let is_own = own == Some(context);
    let is_of_context = (is_own || contexts.others.iter().any(|other| other == context))
        && has_name(hidden_args, context)
        && qualifying_types(hidden_args)
            .iter()
            .all(|&ty| ty == context);
    let ty = &module_types[index];
    is_of_context.then(|| UnopenedType {
        name: format!("{}{}", ty.name, writable_args(args, own)),
        trait_name: format!(
            "{}{}",
            shortest_trait_name(ty, module_types),
            writable_args(trait_args, own)
        ),
        in_context: (!is_own).then(|| context.to_owned()),
    })
}

/// The arguments `args` as the program can write them, or `<…>` when they hold what it cannot: a
/// lifetime that the compiler erased, a part that it left out, or a type of the definition's `own`
/// context, which `#[use_type]` names by an alias.
fn writable_args<'a>(args: &'a str, own: Option<&str>) -> &'a str {
    let is_writable = !args.contains(['\'', '…'])
        && !has_name(args, "_")
        && !own.is_some_and(|own| has_name(args, own));
    if is_writable { args } else { "<…>" }
}

/// The name of the trait of `ty`, or its path when a type of another module has a trait of the
/// name. The path leaves out the module itself, which is private and whose trait the one around it
/// exports.
fn shortest_trait_name(ty: &ModuleType, module_types: &[ModuleType]) -> String {
    let own_name = |ty: &ModuleType| ty.trait_path.rsplit("::").next().map(str::to_owned);
    let name = own_name(ty).unwrap_or_default();
    let is_shared = module_types
        .iter()
        .any(|other| other.trait_path != ty.trait_path && own_name(other).as_ref() == Some(&name));
    if is_shared {
        let inside = format!("::{}::{name}", ty.module_name);
        match ty.trait_path.strip_suffix(&inside) {
            Some(around) => format!("{around}::{name}"),
            None => ty.trait_path.clone(),
        }
    } else {
        name
    }
}
