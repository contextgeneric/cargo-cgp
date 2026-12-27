//! Recognizing the causes that are a state of extensible data.

use cgp::prelude::*;

/// Recognizing the state of a field or a variant that an extensible-data operation does not allow,
/// its absence included.
#[cgp_component(DataStateRecognizer)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanRecognizeDataState<Cause> {
    /// Whether `cause` is the state of a field or variant that an extensible-data operation does
    /// not allow (set twice, not set, held as optional, not optional, extracted twice, not
    /// extracted), a field or variant the operation names that the struct or enum lacks, or a
    /// partial value given where its struct or enum belongs: a cause read off a partial value's
    /// presence markers or a list of fields or variants.
    fn is_data_state(&self, #[dispatch] cause: &Cause) -> bool;
}

/// For a cause that is such a state.
#[cgp_impl(new IsDataState)]
impl<Cause> DataStateRecognizer<Cause> {
    fn is_data_state(&self, _cause: &Cause) -> bool {
        true
    }
}
