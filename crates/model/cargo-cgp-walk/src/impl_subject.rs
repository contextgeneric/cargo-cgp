//! The question of which types an impl is written for.

use cargo_cgp_facts::HasObligationType;
use cgp::prelude::*;

/// Telling an impl for types of one form from a blanket impl.
#[cgp_component(ImplSubjectRecognizer)]
#[use_type(HasObligationType.Obligation)]
pub trait CanRecognizeImplSubject {
    /// Whether the impl that `obligation` is read through names the form of its type, as
    /// `impl<T: Serialize> IntoResponse for Json<T>` does. The impl then says what such a type
    /// needs. A blanket impl, as `impl<F: FnPtr> Eq for F`, takes every type, also one that it is
    /// not meant for. Without an impl, the answer is `false`.
    fn is_met_by_impl_for_type(&self, obligation: Obligation) -> bool;
}
