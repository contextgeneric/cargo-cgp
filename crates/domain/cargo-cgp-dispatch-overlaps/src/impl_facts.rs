//! What the decision on an overlap with a dispatched trait asks of the compiler.

use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;

/// Telling the impls that `#[cgp_auto_dispatch]` writes from any other.
#[cgp_component(AutoDispatchImplRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeAutoDispatchImpl {
    /// Whether the impl `impl_did` is of this crate and `#[cgp_auto_dispatch]` wrote it: the
    /// blanket impl of its trait, or one of the hidden traits that take an enum apart.
    ///
    /// The macro is known by its definition, so an import under another name changes nothing, and
    /// neither do the methods of the trait. An impl that the program writes does not count,
    /// whatever its bounds name, and nor does one of `#[derive_dispatch]`.
    fn is_auto_dispatch_impl(&self, impl_did: DefId) -> bool;
}
