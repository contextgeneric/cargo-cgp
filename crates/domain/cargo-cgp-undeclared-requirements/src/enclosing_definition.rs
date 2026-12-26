//! Deciding which CGP definition a place is in, and which abstract type a trait declares.

use cargo_cgp_facts::{
    CanFindContextParam, CanFindProviderTrait, CanListTraitParams, CanReadAbstractType,
    CanReadComponentKey, HasDefIdType, HasSpanType,
};
use cgp::prelude::*;

use crate::{
    CanListAssociatedItems, CanListBlanketImpls, CanListItemsAround, HasDefinitionTypes, ItemAround,
};

/// The impl or trait of a CGP definition that holds `caret`: the first of
/// [`items_around`](CanListItemsAround::items_around) that is one.
///
/// An impl is one when it declares the parameter `__Context__`. A trait is one when it is the
/// consumer or the provider trait of a component, or has such an impl for every type, as the trait
/// of a `#[cgp_fn]`, a `#[cgp_module]`, or a getter has.
#[cgp_fn]
#[uses(
    CanListItemsAround,
    CanFindContextParam,
    CanFindProviderTrait,
    CanReadComponentKey,
    CanListBlanketImpls
)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasDefinitionTypes.{open ItemAround})]
pub fn enclosing_definition(&self, caret: Span) -> Option<DefId> {
    let items: Vec<ItemAround> = self.items_around(caret);
    items.into_iter().find_map(|item| match item {
        ItemAround::Impl(impl_did) => self.context_param_span(impl_did).map(|_| impl_did),
        ItemAround::Trait(trait_did) => {
            let is_definition = self.provider_trait_of(trait_did).is_some()
                || self.component_key_of(trait_did).is_some()
                || self
                    .blanket_impls(trait_did)
                    .into_iter()
                    .any(|impl_did| self.context_param_span(impl_did).is_some());
            is_definition.then_some(trait_did)
        }
    })
}

/// The name of the abstract type that the trait `trait_did` declares, which
/// `#[use_type(Trait.Type)]` imports, or `None` when the trait is no abstract type's or takes
/// parameters of its own, which the import would have to give.
#[cgp_fn]
#[uses(CanListTraitParams, CanReadAbstractType, CanListAssociatedItems)]
#[use_type(HasDefIdType.DefId)]
pub fn importable_type(&self, trait_did: DefId) -> Option<String> {
    if !self.trait_params(trait_did).is_empty() {
        return None;
    }
    self.abstract_type_key(trait_did)?;
    // An abstract type's trait declares this one item.
    self.associated_types(trait_did).into_iter().next()
}
