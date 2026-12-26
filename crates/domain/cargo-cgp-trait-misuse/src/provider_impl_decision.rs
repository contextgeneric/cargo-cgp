//! Deciding whether a provider-trait impl is written without `#[cgp_provider]`.
//!
//! A provider trait has `IsProviderFor<Component, Context, Params>` as a supertrait, so the impl of
//! the provider trait for a provider struct must come with an impl of `IsProviderFor` for the same
//! struct and component, which `#[cgp_provider]` (and `#[cgp_impl]`, which lowers to it) writes. An
//! impl written by hand has none, and the compiler rejects it on the supertrait bound at the impl's
//! `Self` type.

use cargo_cgp_facts::{CanNameItem, CanNameType, CanReadComponentKey, HasSpanType};
use cgp::prelude::*;

use crate::{
    CanListTypeImpls, CanRecognizeMissingMarker, HasWrittenImplTypes, ImplForType,
    ProviderImplWithoutMacro, SelfType,
};

/// A provider-trait impl without its macro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedMacrolessImpl {
    /// The provider and its trait, worded into the report.
    pub mistake: ProviderImplWithoutMacro,
    /// The names of the impl's own parameters, by which the stage knows the later failures that
    /// the impl's own error covers.
    pub params: Vec<String>,
}

/// The provider-trait impl without its macro whose `Self` type stands at `caret`, where the `E0277`
/// on its missing `IsProviderFor` is reported, or `None` when no such impl is there.
///
/// Postcondition: the impl is for a struct, an enum, or a union, the program wrote its trait, that
/// trait is a provider trait, and the type has no `IsProviderFor` impl for the trait's component.
///
/// An impl at the caret that does not fit is passed, with these exceptions, which end the search:
/// one whose trait does not resolve or is no provider trait, and one for a primitive.
#[cgp_fn]
#[uses(
    CanListTypeImpls,
    CanReadComponentKey,
    CanNameType,
    CanNameItem,
    CanRecognizeMissingMarker
)]
#[use_type(HasSpanType.Span, HasWrittenImplTypes.{open ImplForType, open SelfType})]
pub fn classify_provider_impl_without_macro(&self, caret: Span) -> Option<DetectedMacrolessImpl> {
    let impls: Vec<ImplForType> = self.impls_for_type_at(caret);
    for found in impls {
        if found.is_header_from_macro {
            continue;
        }
        let trait_did = found.trait_did?;
        let key = self.component_key_of(trait_did)?;
        if self.type_name(key).is_none() {
            continue;
        }
        let provider = match found.self_type {
            SelfType::Provider(provider) => provider,
            SelfType::NoDefinition => return None,
            SelfType::Other => continue,
        };
        if !self.lacks_marker(provider, key) {
            continue;
        }
        return Some(DetectedMacrolessImpl {
            mistake: ProviderImplWithoutMacro {
                provider: self.item_name(provider),
                provider_trait: self.item_name(trait_did),
            },
            params: found.params,
        });
    }
    None
}
