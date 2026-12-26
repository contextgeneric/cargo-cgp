//! Deciding whether a `#[default_impl]` registers a provider impl that is generic.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_facts::{
    CanDescribeKeyByOwnName, CanNameType, CanPrintTyByOwnName, CanReadDelegate,
    CanRecognizeNamespace, CanRecognizeParam, HasSpanType,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{
    CanConfirmRegistration, CanListNamedParams, CanListParamImpls, CanReadEntryTrait,
    CanReplaceParam, EntryTrait, GenericDefaultImpl, HasParamImplType, ParamImpl, ParamKind,
};

/// The `#[default_impl]` that an `E0207` at `caret` is about, or `None` when no registration
/// declares the parameter there, which leaves the diagnostic to the later stages.
///
/// The registration, `impl<T, __Components__> Table<…, __Components__> for Key { type Delegate =
/// Provider; }`, copies the parameters of the provider's impl. So one that neither the key nor the
/// table names is unbound, and the caret is on it in the provider's impl.
///
/// Postcondition: a provider that names the parameter (`ShowWith<T>`) is reported only at a key
/// that is a type, which then stands in the parameter's place (`ShowWith<String>`), and only when
/// no other parameter is left in the provider. A constant or a lifetime counts as one that the
/// provider does not name. The answer is `None` for a key without a wording, and for an entry for
/// every key. An entry that the program writes in a namespace has the form of a registration, and
/// is passed as [`is_registration`](CanConfirmRegistration::is_registration) tells it.
#[cgp_fn]
#[uses(
    CanListParamImpls,
    CanReadEntryTrait,
    CanConfirmRegistration,
    CanListNamedParams,
    CanReplaceParam,
    CanRecognizeNamespace,
    CanRecognizeParam,
    CanReadDelegate,
    CanNameType,
    CanDescribeKeyByOwnName,
    CanPrintTyByOwnName
)]
#[use_type(HasSpanType.Span, HasParamImplType.{open ParamImpl})]
pub fn classify_generic_default_impl(&self, caret: Span) -> Option<GenericDefaultImpl> {
    let impls: Vec<ParamImpl> = self.impls_with_param_at(caret);
    for found in &impls {
        // The trait of a wiring table has the form of a namespace too, but an entry's own parameter
        // is another mistake.
        if self.entry_trait(found.trait_did) == Some(EntryTrait::Table)
            || !self.is_namespace(found.trait_did)
            || !self.is_registration(found, &impls)
        {
            continue;
        }
        let param = &found.param;
        let names_param =
            |params: &[u32]| param.kind == ParamKind::Type && params.contains(&param.index);
        if names_param(&found.header_params) {
            continue;
        }
        let provider = self.delegate_of(found.impl_did)?;
        // A provider is a struct, so a type without a declaration is none.
        if self.type_name(provider).is_none() {
            continue;
        }
        let provider_at_key = names_param(&self.params_named_in(provider))
            .then(|| self.replace_param(provider, found.impl_did, param.index, found.self_ty));
        if provider_at_key.is_some_and(|at_key| self.holds_param(at_key)) {
            continue;
        }
        let key = match self.describe_key_by_own_name(found.self_ty, found.impl_did)? {
            WiringKey::Type(text) => text,
            WiringKey::Path(text) | WiringKey::Component(text) if provider_at_key.is_none() => text,
            _ => return None,
        };
        return Some(GenericDefaultImpl {
            provider: self.print_ty_by_own_name(provider),
            key,
            parameter: param.name.clone(),
            provider_at_key: provider_at_key.map(|at_key| self.print_ty_by_own_name(at_key)),
        });
    }
    None
}
