//! Naming the fieldless variant that a cause is below.

use cgp::prelude::*;

/// Naming the fieldless variant whose `Nil` payload a cause's path looks up, for its `help`.
#[cgp_component(FieldlessVariantNamer)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanNameFieldlessVariant<Cause> {
    /// Name `variant` as the fieldless variant whose `Nil` payload `cause` looks up, when its path
    /// ends in `Nil`. Any other cause is unchanged.
    ///
    /// Precondition: `cause` is below the dispatch step to `variant`.
    fn name_fieldless_variant(&self, #[dispatch] cause: &mut Cause, variant: &str);
}
