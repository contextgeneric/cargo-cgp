//! Taking one kind of cause out of an enum of causes.

use cgp::core::field::traits::{ExtractField, HasExtractor};
use cgp::prelude::*;

/// An enum of causes that holds a `Cause` in its variant `Variant`, such as
/// `Symbol!("MissingWiring")`. Every enum that derives `CgpData` implements this for each of its
/// variants, so a provider for one kind of cause can read that kind without naming the enum.
pub trait HoldsCause<Variant, Cause> {
    /// The cause that this one holds, or `None` when it is of another kind.
    fn into_cause(self, variant: PhantomData<Variant>) -> Option<Cause>;
}

impl<Causes, Variant, Cause> HoldsCause<Variant, Cause> for Causes
where
    Causes: HasExtractor<Extractor: ExtractField<Variant, Value = Cause>>,
{
    fn into_cause(self, variant: PhantomData<Variant>) -> Option<Cause> {
        self.to_extractor().extract_field(variant).ok()
    }
}
