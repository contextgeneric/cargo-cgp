//! The question of whether an impl declares a dependency under the wrong trait.

use cgp::prelude::*;

use crate::HasDefIdType;

/// Recognizing a dependency that names a component's provider trait.
///
/// `#[uses(Greeter)]` bounds the context by the provider trait without the context that the trait
/// takes first, where the consumer trait belongs. The bound itself is reported, and a call of the
/// consumer trait's method in the same impl then fails because of it.
#[cgp_component(MisusedDependencyRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeMisusedDependency {
    /// Whether the impl `impl_did` has a bound on a type named `Self` or `__Context__` by the trait
    /// `provider_did`, with none of the trait's type arguments or with all but one. Lifetimes and
    /// constants do not count. An impl of another crate has none.
    ///
    /// Precondition: `provider_did` is a provider trait.
    fn names_provider_trait_in_uses(&self, impl_did: DefId, provider_did: DefId) -> bool;
}
