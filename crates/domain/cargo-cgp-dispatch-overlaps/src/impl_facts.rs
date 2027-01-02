//! What the decision on an overlap with a dispatched trait asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Telling the impls that `#[cgp_auto_dispatch]` writes from any other.
#[cgp_component(AutoDispatchImplRecognizer)]
#[prefix(@cargo_cgp.dispatch_overlaps in DefaultNamespace)]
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

/// Telling the types that no crate defines from any other.
#[cgp_component(BuiltInTypeRecognizer)]
#[prefix(@cargo_cgp.dispatch_overlaps in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeBuiltInType {
    /// Whether `ty` is a type of the language, such as a number, a tuple, an array, a reference, or
    /// a function pointer, whatever types it holds. A struct, an enum, or a union is none, and
    /// neither is a type parameter or an associated type, whatever that stands for.
    fn is_built_in_type(&self, ty: Ty) -> bool;
}
