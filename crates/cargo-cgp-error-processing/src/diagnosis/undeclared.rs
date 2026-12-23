//! The rustc-free models and wording for an undeclared-trait failure (`[CGP-E030]`) and for a
//! composite body that calls its steps out of order (`[CGP-E072]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md` and
//! `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cgp::prelude::*;

use crate::code::{COMPOSITE_STEP_OUT_OF_ORDER, UNDECLARED_TRAIT};
use crate::diagnosis::class_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent};
use crate::diagnosis::span_policy::SpanPolicy;
use crate::diagnosis::wording::quoted_list;

/// A CGP trait a `#[cgp_fn]`/`#[cgp_impl]` body calls without declaring it as a dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndeclaredTrait {
    /// The trait's name (a CGP consumer trait, or a `#[cgp_fn]`/`#[blanket_trait]` blanket trait),
    /// as the header states it.
    pub trait_name: String,
    /// The bound the body needs, as `#[uses(…)]` writes it: the trait with the arguments the call
    /// fixes (`CanFormatPair<(u32, u64)>`), each argument the call does not give away written as
    /// the trait's own parameter name. `None` when the tool cannot write the bound at all.
    pub bound: Option<String>,
    /// The trait's parameters the call does not give away, named in `bound` for the reader to
    /// replace.
    pub unresolved: Vec<String>,
}

/// Word an [`UndeclaredTrait`] into the `[CGP-E030]` header that replaces the raw `E0599`,
/// naming the trait rather than the generated `__Context__` and its transitive `HasField`
/// bound. The kept caret (left on the method call) says *where*; this says *what*.
pub fn plan_undeclared_trait(undeclared: &UndeclaredTrait) -> String {
    format!(
        "[{UNDECLARED_TRAIT}] the trait `{}` is used but not declared as a dependency",
        undeclared.trait_name,
    )
}

/// The `help` accompanying the header, the fix the raw error never states: declare the trait
/// with `#[uses(…)]` so it becomes a bound on the generated context and the call can resolve.
/// `None` when the bound cannot be written. A parameter the call does not give away stays named,
/// and the help says to replace it.
pub fn undeclared_trait_help(undeclared: &UndeclaredTrait) -> Option<String> {
    let bound = undeclared.bound.as_ref()?;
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

/// A builder step that a `#[cgp_builder]` body calls too early: on an earlier step's output, before
/// that step produces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositeStepOutOfOrder {
    /// The method of the step the body calls, such as `build_database`.
    pub step: String,
    /// The type parameter the chain names for the step's input, such as `WithConfig`.
    pub input: String,
    /// The method of the step whose output `input` is, such as `build_config`.
    pub producer: String,
}

/// Word a [`CompositeStepOutOfOrder`] into the `[CGP-E072]` header that replaces the raw `E0599`.
/// The raw message names only a type parameter. The header names the step, its input, and the step
/// that produces the input.
pub fn plan_composite_step_out_of_order(out_of_order: &CompositeStepOutOfOrder) -> String {
    format!(
        "[{COMPOSITE_STEP_OUT_OF_ORDER}] the builder step `{}` runs on `{}`, the output of `{}` in \
         the chain that `#[use_builder]` declares",
        out_of_order.step, out_of_order.input, out_of_order.producer,
    )
}

/// The `help` accompanying the header: call the producing step first, in the chain's order.
pub fn composite_step_out_of_order_help(out_of_order: &CompositeStepOutOfOrder) -> String {
    format!(
        "call `{}` first, as the chain declares",
        out_of_order.producer
    )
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

/// Plans a `#[cgp_builder]` body that calls a step before the step whose output it runs on
/// (`[CGP-E072]`).
#[cgp_impl(new PlanCompositeStepOutOfOrder)]
impl ClassPlanner<CompositeStepOutOfOrder> {
    fn plan_class(&self, class: &CompositeStepOutOfOrder) -> ClassPlan {
        ClassPlan {
            header: plan_composite_step_out_of_order(class),
            notes: Vec::new(),
            helps: vec![composite_step_out_of_order_help(class)],
        }
    }

    fn span_policy(&self, _class: &CompositeStepOutOfOrder) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
