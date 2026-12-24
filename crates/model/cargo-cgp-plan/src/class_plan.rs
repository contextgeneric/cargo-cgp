//! The plan of a class that the emitter reshapes before the typed resolver, and the component that
//! asks for it.
//!
//! Each such class words its diagnostic through a header function and, for most, help and note
//! functions with their own return shapes (a `String`, an `Option`, or a `Vec`). A [`ClassPlan`]
//! gathers one class's wording into one value, so the emitter writes every reshape the same way.
//! The provider of a class sits beside its wording functions, which own the text and its tests, and
//! only composes them. The typed resolver's wording has a plan of its own, `DiagnosisPlan` in
//! `cargo-cgp-error-processing`, since its note is rendered at the flush rather than when the
//! diagnostic arrives.

use cgp::prelude::*;

use crate::span_policy::SpanPolicy;

/// The wording of one reshaped diagnostic: the coded header that replaces rustc's message, the
/// notes that say why the program fails, and the `help`s that name the fix. A class with no note,
/// or with no fix it can state, leaves that list empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassPlan {
    /// The coded header that replaces rustc's message.
    pub header: String,
    /// The notes that say why the program fails, in order.
    pub notes: Vec<String>,
    /// The `help`s that name the fix, in order.
    pub helps: Vec<String>,
}

/// Wording a class of mistake: its plan, and which of rustc's spans stay beside it. A context that
/// wires an enum of classes to [`UseDispatch`](cgp::core::component::UseDispatch) words it as the
/// payload of its variant.
#[cgp_component(ClassPlanner)]
#[derive_dispatch]
pub trait CanPlanClass<Class> {
    /// The header, notes, and `help`s of `class`.
    fn plan_class(&self, #[dispatch] class: &Class) -> ClassPlan;

    /// Which of rustc's spans the report of `class` keeps.
    fn span_policy(&self, #[dispatch] class: &Class) -> SpanPolicy;
}

/// Plans any class as its context does, without the `help`s, for a report whose structured
/// suggestion carries the fix that they name. A caller names this provider in place of the
/// context's own.
#[cgp_impl(new PlanBesideFix)]
#[uses(CanPlanClass<Class>)]
impl<Class> ClassPlanner<Class> {
    fn plan_class(&self, class: &Class) -> ClassPlan {
        ClassPlan {
            helps: Vec::new(),
            ..CanPlanClass::plan_class(self, class)
        }
    }

    fn span_policy(&self, class: &Class) -> SpanPolicy {
        CanPlanClass::span_policy(self, class)
    }
}
