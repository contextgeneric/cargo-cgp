//! Deciding which module type a body names without its context (`[CGP-E074]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/module-types.md`.

use cargo_cgp_facts::{CanRecognizeMacroImpl, HasDefIdType, HasSpanType};
use cgp::prelude::*;

use crate::{
    AliasUse, CanFindAliasUse, CanReadModuleAlias, HasAliasUseType, ModuleTypeWithoutContext,
};

/// The module type that the path at `caret` names, with what the program can write as its context,
/// or `None` when the path names something else.
///
/// The context is the one that the signature around the path, or the header of the impl, gives the
/// types of the module. When neither gives one, it is `Self` in the impl of a `#[cgp_fn]`, a
/// `#[cgp_impl]`, or a `#[cgp_module]`, and unknown in any other function. It is unknown too when
/// they give more than one.
#[cgp_fn]
#[uses(CanFindAliasUse, CanReadModuleAlias, CanRecognizeMacroImpl)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasAliasUseType.{open AliasUse})]
pub fn classify_module_type_without_context(
    &self,
    caret: Span,
) -> Option<ModuleTypeWithoutContext> {
    let used: AliasUse = self.alias_use_at(caret)?;
    let alias = self.module_alias(used.alias)?;
    let in_definition = used
        .impl_did
        .is_some_and(|impl_did| self.is_definition_impl(impl_did));
    let context = match used.contexts_around.as_slice() {
        [] => in_definition.then(|| "Self".to_owned()),
        [one] => Some(one.clone()),
        _ => None,
    };
    Some(ModuleTypeWithoutContext {
        name: alias.name,
        written: used.written,
        context,
        params_after_context: alias.params_after_context,
        // Outside a definition, no macro would have written the context.
        macro_call: used.macro_call.filter(|_| in_definition),
    })
}
