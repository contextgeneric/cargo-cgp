//! The questions of which traits are parts of CGP's own machinery.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cgp::prelude::*;

/// Telling the trait of a table's entries from any other.
#[cgp_component(TableLookupRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeTableLookup {
    /// Whether `trait_did` is CGP's `DelegateComponent`, which a type implements for each key that
    /// its wiring has an entry for. A requirement of it that fails is an entry that is missing.
    fn is_table_lookup(&self, trait_did: DefId) -> bool;
}

/// Telling a check of a provider from the trait that it checks.
#[cgp_component(ProviderCheckRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeProviderCheck {
    /// Whether `trait_did` is CGP's `CanUseComponent` or `IsProviderFor`. An impl that a macro of
    /// CGP writes requires such a trait beside the consumer or the provider trait that it checks,
    /// so what makes the check fail is found below that other trait too.
    fn is_provider_check(&self, trait_did: DefId) -> bool;
}

/// Telling the trait of a struct's fields from any other.
#[cgp_component(FieldAccessRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeFieldAccess {
    /// Whether `trait_did` is CGP's `HasField`, which a struct implements for each of its fields.
    /// The trait that changes a field, `HasFieldMut`, is another one.
    fn is_field_access(&self, trait_did: DefId) -> bool;
}

/// Telling the provider that looks an entry up along a path from any other.
#[cgp_component(RedirectLookupRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeRedirectLookup {
    /// Whether `ty` is CGP's `RedirectLookup`, which a namespace or an `open` entry puts between a
    /// component and the entry that has its provider.
    fn is_redirect_lookup(&self, ty: Ty) -> bool;
}
