//! Deciding whether a `#[default_impl]` registers a provider impl that is generic.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_facts::{
    CanDescribeKeyByOwnName, CanNameType, CanPrintTyByOwnName, CanReadDelegate,
    CanRecognizeNamespace, CanRecognizeParam, HasDefIdType, HasSpanType,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{
    CanConfirmRegistration, CanListNamedParams, CanListParamImpls, CanReadEntryTrait,
    CanReplaceParam, EntryTrait, GenericDefaultImpl, HasParamImplType, ParamImpl, ParamKind,
    ProviderUse,
};

/// The `#[default_impl]` that an `E0207` at `caret` is about, with the impl of its registration, or
/// `None` when no registration declares the parameter there, which leaves the diagnostic to the
/// later stages.
///
/// The registration, `impl<T, __Components__> Table<…, __Components__> for Key { type Delegate =
/// Provider; }`, copies the parameters of the provider's impl. So one that neither the key nor the
/// table names is unbound, and the caret is on it in the provider's impl.
///
/// Postcondition: a provider that names a type parameter (`ShowWith<T>`) is reported only at a key
/// that is a type, which then stands in the parameter's place (`ShowWith<String>`), and only when
/// no other parameter is left in the provider. One that names a constant or a lifetime is reported
/// at any key, for each such parameter apart, since the program has to choose what to register. The
/// answer is `None` for a key without a wording, and for an entry for every key. An entry that the
/// program writes in a namespace has the form of a registration, and is passed as
/// [`is_registration`](CanConfirmRegistration::is_registration) tells it.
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
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasParamImplType.{open ParamImpl})]
pub fn classify_generic_default_impl(&self, caret: Span) -> Option<(DefId, GenericDefaultImpl)> {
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
        if found.header_params.contains(&param.index) {
            continue;
        }
        let provider = self.delegate_of(found.impl_did)?;
        // A provider is a struct, so a type without a declaration is none.
        if self.type_name(provider).is_none() {
            continue;
        }
        let provider_use = match param.kind {
            _ if !self.params_named_in(provider).contains(&param.index) => ProviderUse::Unnamed,
            ParamKind::Const => ProviderUse::Value,
            ParamKind::Lifetime => ProviderUse::Lifetime,
            ParamKind::Type => {
                let at_key =
                    self.replace_param(provider, found.impl_did, param.index, found.self_ty);
                if self.holds_param(at_key) {
                    continue;
                }
                ProviderUse::AtKey(self.print_ty_by_own_name(at_key))
            }
        };
        let key = match self.describe_key_by_own_name(found.self_ty, found.impl_did)? {
            WiringKey::Type(text) => text,
            // A path or a component is no type that a provider could take.
            WiringKey::Path(text) | WiringKey::Component(text)
                if !matches!(provider_use, ProviderUse::AtKey(_)) =>
            {
                text
            }
            _ => return None,
        };
        let mistake = GenericDefaultImpl {
            provider: self.print_ty_by_own_name(provider),
            key,
            parameter: param.name.clone(),
            provider_use,
        };
        return Some((found.impl_did, mistake));
    }
    None
}
