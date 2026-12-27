//! The plan of a class that the emitter reshapes before the typed resolver, and the component that
//! asks for it.
//!
//! A [`ClassPlan`] holds the wording of one class in one value, so the emitter writes every reshape
//! the same way. The provider of a class sits beside its model, and holds the text of the header
//! and the notes. The fixes are a question of their own, [`CanHelpClass`](crate::CanHelpClass), so
//! no header and no note depends on them. The typed resolver's wording has a plan of its own,
//! `DiagnosisPlan` in `cargo-cgp-diagnosis-plan`, since its note is rendered at the flush rather
//! than when the diagnostic arrives.

use cgp::prelude::*;

use crate::span_policy::SpanPolicy;

/// The wording of one reshaped diagnostic: the coded header that replaces rustc's message, and the
/// notes that say why the program fails. A class without a note leaves the list empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassPlan {
    /// The coded header that replaces rustc's message.
    pub header: String,
    /// The notes that say why the program fails, in order.
    pub notes: Vec<String>,
}

/// Wording a class of mistake: its plan, and which of rustc's spans stay beside it. A context that
/// wires an enum of classes to [`UseDispatch`](cgp::core::component::UseDispatch) words it as the
/// payload of its variant.
#[cgp_component(ClassPlanner)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanPlanClass<Class> {
    /// The header and the notes of `class`.
    fn plan_class(&self, #[dispatch] class: &Class) -> ClassPlan;

    /// Which of rustc's spans the report of `class` keeps.
    fn span_policy(&self, #[dispatch] class: &Class) -> SpanPolicy;
}
