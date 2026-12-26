//! Deciding which abstract type a definition uses without importing it (`[CGP-E035]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    CanFindContextParam, CanNameInScope, CanNameItem, CanReadByteRange, HasDefIdType, HasSpanType,
};
use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;
use cgp::prelude::*;

use crate::{
    CanListBareTypes, CanListBlanketImpls, CanListContextParamImpls, CanSearchTraits,
    ContextParamImpl, EnclosingDefinition, HasDefinitionTypes, ImportableType,
    UnimportedAbstractType,
};

/// An abstract type that a definition uses without importing it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedUnimportedAbstractType<DefId> {
    /// The type and its trait, which has the name of the module around the use for it, or else that
    /// of its declaration.
    pub unimported: UnimportedAbstractType,
    /// The impl or trait that the use is in.
    pub item: DefId,
    /// The trait that declares the type.
    pub trait_did: DefId,
    /// The places where the definition writes the type by its bare name, which the import fixes
    /// too.
    pub bare_uses: Vec<ByteRange>,
}

/// The abstract type `type_name` that the definition at `caret` uses on `qself`, or `None` when the
/// type that is missing there has another cause.
///
/// `qself` has to be the context of the definition, `Self` or `__Context__`, and one trait alone
/// has to declare an [importable](ImportableType) type of the name. A second one leaves open which
/// to import.
#[cgp_fn]
#[uses(
    EnclosingDefinition,
    ImportedTypeTrait,
    CanNameInScope,
    CanNameItem,
    BareUses
)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId)]
pub fn classify_unimported_abstract_type(
    &self,
    caret: Span,
    type_name: &str,
    qself: &str,
) -> Option<DetectedUnimportedAbstractType<DefId>> {
    if qself != "Self" && qself != CGP_IMPL_CONTEXT_PARAM {
        return None;
    }
    let item = self.enclosing_definition(caret)?;
    let trait_did = self.imported_type_trait(type_name)?;
    Some(DetectedUnimportedAbstractType {
        unimported: UnimportedAbstractType {
            type_name: type_name.to_owned(),
            trait_name: self
                .name_in_scope(trait_did, item)
                .unwrap_or_else(|| self.item_name(trait_did)),
        },
        item,
        trait_did,
        bare_uses: self.bare_uses(item, type_name),
    })
}

/// The places where the CGP definition `item` writes the type `name` that nothing declares, in
/// `item` and in each impl over `__Context__` that the same macro call wrote. `#[cgp_fn]` writes a
/// trait and its impl, and `#[cgp_module]` an impl for the public functions and one for the others.
///
/// A place that a macro copied into several of them comes several times.
#[cgp_fn]
#[uses(
    CanListBareTypes,
    CanListBlanketImpls,
    CanListContextParamImpls,
    CanFindContextParam,
    CanReadByteRange
)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasDefinitionTypes.{open ContextParamImpl})]
pub fn bare_uses(&self, item: DefId, name: &str) -> Vec<ByteRange> {
    let of_trait = || {
        let mut impls = self.blanket_impls(item).into_iter();
        impls.find_map(|impl_did| self.context_param_span(impl_did))
    };
    let call = self.context_param_span(item).or_else(of_trait);
    let call = call.map(Self::byte_range);
    let impls: Vec<ContextParamImpl> = self.context_param_impls();
    let siblings = impls
        .into_iter()
        .filter(|found| Some(found.context_param) == call && found.impl_did != item)
        .map(|found| found.impl_did);
    std::iter::once(item)
        .chain(siblings)
        .flat_map(|owner| self.bare_types(owner, name))
        .collect()
}

/// The only trait that declares an [importable](ImportableType) type named `name`, or `None` when
/// there is none or more than one.
#[cgp_fn]
#[uses(CanSearchTraits, ImportableType)]
#[use_type(HasDefIdType.DefId)]
pub fn imported_type_trait(&self, name: &str) -> Option<DefId> {
    let mut declaring = self
        .traits_with_type(name)
        .into_iter()
        .filter(|&trait_did| self.importable_type(trait_did).is_some());
    let only = declaring.next()?;
    declaring.next().is_none().then_some(only)
}
