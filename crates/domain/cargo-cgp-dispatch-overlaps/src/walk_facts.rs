//! What the decision on an overlap with a dispatched trait asks of the compiler.

use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;

/// Recognizing an impl that starts or continues a dispatch walk.
#[cgp_component(WalkBoundRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeWalkBound {
    /// Whether a bound that the impl `impl_did` states itself is on a dispatch walk, the hidden
    /// trait by which a macro tries the variants of an enum one after the other, as
    /// [`CanReadDispatchWalk`](cargo_cgp_facts::CanReadDispatchWalk) knows it. The type that the
    /// bound is on does not count, and neither does who wrote the impl.
    ///
    /// These impls have such a bound:
    ///
    /// - the blanket impl of a `#[cgp_auto_dispatch]` trait, when the trait has a method. The macro
    ///   writes a walk for each method, and none for a trait without one.
    /// - the impls for `UseDispatch` that `#[derive_dispatch]` writes.
    /// - the step of a walk itself, which goes on with the variants that are left.
    /// - an impl of the program that names the hidden trait, for which it has no use.
    fn has_walk_bound(&self, impl_did: DefId) -> bool;
}
