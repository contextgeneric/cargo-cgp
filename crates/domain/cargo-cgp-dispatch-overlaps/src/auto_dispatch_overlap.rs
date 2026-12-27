//! The rustc-free model and wording for a hand-written impl that overlaps a `#[cgp_auto_dispatch]`
//! trait's blanket impl (`[CGP-E023]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::AUTO_DISPATCH_OVERLAP;

/// The type that a hand-written impl of a `#[cgp_auto_dispatch]` trait names, by the fix its
/// overlap needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlapTarget {
    /// `Nil`, the payload of a fieldless variant.
    Nil,
    /// A type of another crate, such as `String`, held as a payload.
    Foreign,
    /// A type that no crate defines, such as `f64`, a tuple, or a reference, held as a payload.
    BuiltIn,
    /// A type that the impl names through an associated type and that the program does not define,
    /// such as `String` for `<App as HasNameType>::Name`, held as a payload.
    Associated,
    /// A type of the checked crate that the blanket impl covers, such as the extensible enum. An
    /// overlap with a local type means that the type meets the blanket impl's bounds (assumed from
    /// coherence, which reasons exactly about a local type's impls of an upstream trait).
    Extensible,
}

/// A hand-written impl of a `#[cgp_auto_dispatch]` trait that overlaps the macro's blanket impl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoDispatchOverlap {
    /// The `#[cgp_auto_dispatch]` trait.
    pub trait_name: String,
    /// The `Self` type of the hand-written impl, as the program writes it, or the type that an
    /// associated type stands for.
    pub self_ty: String,
    /// What the `Self` type is.
    pub target: OverlapTarget,
}

/// Plans an impl beside a `#[cgp_auto_dispatch]` trait's blanket impl (`[CGP-E023]`).
///
/// The note says why the impl overlaps. A foreign type may become extensible in its own crate, and
/// a built-in one in any other, which rustc's dropped notes said, and a local one already is.
#[cgp_impl(new PlanAutoDispatchOverlap)]
#[default_impl(AutoDispatchOverlap in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<AutoDispatchOverlap> {
    fn plan_class(&self, overlap: &AutoDispatchOverlap) -> ClassPlan {
        let AutoDispatchOverlap {
            trait_name,
            self_ty,
            target,
        } = overlap;
        let reason = match target {
            OverlapTarget::Nil | OverlapTarget::Foreign => format!(
                "`{self_ty}` belongs to another crate, which may make it an extensible type in a \
                 later version"
            ),
            OverlapTarget::BuiltIn => format!(
                "`{self_ty}` is a built-in type, which another crate may make an extensible type"
            ),
            OverlapTarget::Associated => {
                format!("another crate may make `{self_ty}` an extensible type")
            }
            OverlapTarget::Extensible => format!(
                "`{self_ty}` is an extensible type, so the macro already implements `{trait_name}` \
                 for it by calling each variant's payload"
            ),
        };
        ClassPlan {
            header: format!(
                "[{AUTO_DISPATCH_OVERLAP}] `#[cgp_auto_dispatch]` implements `{trait_name}` for \
                 every extensible type, so the impl for `{self_ty}` overlaps it"
            ),
            notes: vec![reason],
        }
    }

    fn span_policy(&self, _class: &AutoDispatchOverlap) -> SpanPolicy {
        // rustc's two carets show the two impls.
        SpanPolicy::Keep
    }
}

/// Helps with an impl beside the blanket impl, by its [`OverlapTarget`].
#[cgp_impl(new HelpAutoDispatchOverlap)]
#[default_impl(AutoDispatchOverlap in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<AutoDispatchOverlap> {
    fn class_helps(&self, overlap: &AutoDispatchOverlap) -> Vec<String> {
        let AutoDispatchOverlap {
            trait_name,
            self_ty,
            target,
        } = overlap;
        let help = match target {
            OverlapTarget::Nil => format!(
                "give each fieldless variant a local payload struct, and implement `{trait_name}` \
                 for that struct, or dispatch the enum with `#[derive_dispatch]`"
            ),
            OverlapTarget::Foreign | OverlapTarget::BuiltIn | OverlapTarget::Associated => format!(
                "hold `{self_ty}` in a local payload struct, and implement `{trait_name}` for that \
                 struct, or dispatch the enum with `#[derive_dispatch]`"
            ),
            OverlapTarget::Extensible => format!(
                "remove the impl for `{self_ty}`, or use `#[derive_dispatch]` on a component for \
                 an enum whose behavior differs from its payloads'"
            ),
        };
        vec![help]
    }
}
