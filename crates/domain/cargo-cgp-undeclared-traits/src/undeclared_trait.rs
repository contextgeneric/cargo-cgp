//! The rustc-free model and wording for an undeclared-trait failure (`[CGP-E030]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md`.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
use cgp::prelude::*;

use crate::code::UNDECLARED_TRAIT;

/// A CGP trait that the body of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]` calls without
/// declaring it as a dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndeclaredTrait {
    /// The trait's name (a CGP consumer trait, or a `#[cgp_fn]`/`#[blanket_trait]` blanket trait):
    /// the one that the module around the call has for it, or else that of its declaration.
    pub trait_name: String,
    /// The bound the body needs, as `#[uses(…)]` writes it: the trait with the arguments the call
    /// fixes (`CanFormatPair<(u32, u64)>`), each argument the call does not give away written as
    /// the trait's own parameter name. The trait has the module's name for it, or else its public
    /// one, and last arguments that equal their defaults are left out. `None` when the tool cannot
    /// write the bound at all.
    pub bound: Option<String>,
    /// The trait's parameters the call does not give away, named in `bound` for the reader to
    /// replace.
    pub unresolved: Vec<String>,
    /// Whether the name that `bound` has for the trait stands for it where the definition is. An
    /// attribute with another name would not compile.
    pub is_in_scope: bool,
}

/// Word an [`UndeclaredTrait`] into the `[CGP-E030]` header that replaces the raw `E0599`,
/// naming what is missing rather than the generated `__Context__` and its transitive `HasField`
/// bound. The kept caret (left on the method call) says *where*; this says *what*.
///
/// Postcondition: the header names the bound when it can be written and the call fixes every
/// argument, so calls that need one trait with other arguments have other headers. Otherwise it
/// names the trait alone, and a parameter for the reader to replace stands only in the help.
pub fn plan_undeclared_trait(undeclared: &UndeclaredTrait) -> String {
    let missing = match &undeclared.bound {
        Some(bound) if undeclared.unresolved.is_empty() => bound,
        _ => &undeclared.trait_name,
    };
    format!("[{UNDECLARED_TRAIT}] the trait `{missing}` is used but not declared as a dependency")
}

/// The `help` accompanying the header, the fix the raw error never states: declare the trait with
/// `#[uses(…)]` so it becomes a bound on the generated context and the call can resolve. `None`
/// when the bound cannot be written, or names a trait that is not in scope. A parameter the call
/// does not give away stays named, and the help says to replace it.
pub fn undeclared_trait_help(undeclared: &UndeclaredTrait) -> Option<String> {
    let bound = undeclared
        .bound
        .as_ref()
        .filter(|_| undeclared.is_in_scope)?;
    let declare = format!("declare it as a dependency with `#[uses({bound})]`");
    Some(match undeclared.unresolved.len() {
        0 => declare,
        1 => format!(
            "{declare}, with the type the call uses in place of {}",
            quoted_list(&undeclared.unresolved),
        ),
        _ => format!(
            "{declare}, with the types the call uses in place of {}",
            quoted_list(&undeclared.unresolved),
        ),
    })
}

/// Plans a trait that a CGP body uses without declaring it (`[CGP-E030]`), with a help when the
/// bound can be written.
#[cgp_impl(new PlanUndeclaredTrait)]
impl ClassPlanner<UndeclaredTrait> {
    fn plan_class(&self, class: &UndeclaredTrait) -> ClassPlan {
        ClassPlan {
            header: plan_undeclared_trait(class),
            notes: Vec::new(),
            helps: undeclared_trait_help(class).into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &UndeclaredTrait) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
