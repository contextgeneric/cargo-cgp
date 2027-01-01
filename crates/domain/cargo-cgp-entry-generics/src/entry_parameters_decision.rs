//! Deciding whether a wiring entry has generic parameters that its key skips.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_facts::{
    CanDescribeKeyByOwnName, CanNameType, CanPrintTyByOwnName, CanReadByteRange, CanReadDelegate,
    CanRecognizeNamespace, CanRecognizeRedirect, HasDefIdType, HasSpanType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    CanDescribeNamespaceByOwnName, CanListImplParams, CanListNamedParams, CanListParamBounds,
    CanListParamImpls, CanReadEntryTrait, CanReadStatementType, EntryParameter,
    EntryParametersNotInKey, EntryTable, EntryTrait, HasParamBoundType, HasParamImplType,
    ImplParam, ParamBound, ParamImpl, ParamKind, ParameterUse, unbound_params, written_key,
};

/// The wiring entry that an `E0207` at `caret` is about, when its key leaves out a parameter that
/// the entry declares there, with an impl of the entry, or `None` when no such entry is there,
/// which leaves the diagnostic to the later stages.
///
/// `<T> GreeterComponent: GreetWith<T>` in the wiring of `Person` lowers to
/// `impl<T> DelegateComponent<GreeterComponent> for Person`, with an impl of `IsProviderFor`, and
/// under `delegate_and_check_components!` with one of the check. The same entry of a
/// `cgp_namespace!` lowers to an impl of the namespace for the key. Only the key and the table bind
/// a parameter there, so the compiler reports each one that the key leaves out, once per impl.
///
/// Postcondition: the mistake names every parameter that the compiler rejects so, so each of those
/// errors gives the same one, with the same impl. A lifetime is among them when the entry's value
/// uses it. The answer is `None` when the key has no wording, and for an entry for every key. An
/// entry of a `for` loop over a namespace whose variable is unbound is none, and neither is a
/// registration that a `#[default_impl]` writes. A loop over a table that is no namespace to
/// [`CanRecognizeNamespace`] reads as an entry with the loop's variables.
#[cgp_fn]
#[uses(
    CanListParamImpls,
    CanReadEntryTrait,
    CanListImplParams,
    CanListNamedParams,
    CanReadByteRange,
    CanRecognizeNamespace,
    CanConfirmRegistration,
    CanBindLoopVariable,
    CanReadDelegate,
    CanReadParameterUse,
    CanReadStatementType,
    CanDescribeKeyByOwnName,
    CanDescribeNamespaceByOwnName,
    CanPrintTyByOwnName
)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasParamImplType.{open ParamImpl})]
pub fn classify_entry_parameters_not_in_key(
    &self,
    caret: Span,
) -> Option<(DefId, EntryParametersNotInKey)> {
    let impls: Vec<ParamImpl> = self.impls_with_param_at(caret);
    let place = Self::byte_range(caret);
    for found in &impls {
        // The trait of a wiring table has the form of a namespace too, so it is told apart first.
        let in_context = self.entry_trait(found.trait_did) == Some(EntryTrait::Table);
        if !in_context
            && (!self.is_namespace(found.trait_did) || self.is_registration(found, &impls))
        {
            continue;
        }
        let delegate = self.delegate_of(found.impl_did);
        let unbound = unbound_params(
            &found.header_params,
            &self.param_bindings(found.impl_did),
            &delegate.map_or_else(Vec::new, |delegate| self.params_named_in(delegate)),
            self.impl_params(found.impl_did),
        );
        if !unbound.iter().any(|param| param.range == place)
            || self.binds_loop_variable(found.impl_did, &unbound)
        {
            continue;
        }
        // A context's entry is an impl of `DelegateComponent<Key>` for the context, and a
        // namespace's one of `Namespace<…>` for the key.
        let key = if in_context {
            found.first_arg?
        } else {
            found.self_ty
        };
        let key = written_key(self.describe_key_by_own_name(key, found.impl_did)?)?;
        let table = if in_context {
            EntryTable::Context(self.print_ty_by_own_name(found.self_ty))
        } else {
            EntryTable::Namespace(self.describe_namespace_by_own_name(found.impl_did))
        };
        let written = self.statement_type(found.impl_did).or(delegate);
        let used = self.parameter_use(written, &unbound);
        let parameters = unbound.into_iter().map(|param| EntryParameter {
            name: param.name,
            kind: param.kind,
        });
        let mistake = EntryParametersNotInKey {
            table,
            key,
            parameters: parameters.collect(),
            used,
        };
        return Some((found.impl_did, mistake));
    }
    None
}

/// Whether `entry`, an impl of a namespace, is a registration that a `#[default_impl]` wrote, where
/// `impls` are those that declare the parameter in question.
///
/// Postcondition: `true` exactly when another impl of `impls` is of neither a namespace nor a
/// wiring entry. A registration copies the parameters of its provider's impl, which then declares
/// the same one, while an entry that the program wrote declares its own.
#[cgp_fn(CanConfirmRegistration)]
#[uses(CanReadEntryTrait, CanRecognizeNamespace)]
#[use_type(HasParamImplType.{open ParamImpl})]
pub fn is_registration(&self, entry: &ParamImpl, impls: &[ParamImpl]) -> bool {
    impls.iter().any(|other| {
        other.impl_did != entry.impl_did
            && self.entry_trait(other.trait_did).is_none()
            && !self.is_namespace(other.trait_did)
    })
}

/// Whether one of the parameters `unbound` of the impl `impl_did` is the variable of a `for` loop,
/// which `[CGP-E017]` is about. The namespace that the loop runs over bounds its variable.
#[cgp_fn(CanBindLoopVariable)]
#[uses(CanListParamBounds, CanRecognizeNamespace)]
#[use_type(HasDefIdType.DefId, HasParamBoundType.{open ParamBound})]
pub fn binds_loop_variable(&self, impl_did: DefId, unbound: &[ImplParam]) -> bool {
    let bounds: Vec<ParamBound> = self.param_bounds(impl_did);
    bounds.iter().any(|bound| {
        unbound.iter().any(|param| param.index == bound.param) && self.is_namespace(bound.trait_did)
    })
}

/// What in an entry uses the parameters `unbound`, where the program wrote `value` for its key.
///
/// The answer is the provider when it names one of them. It is the value when another part of that
/// does, such as the table that a `->` entry forwards to or the path of a redirect. Otherwise
/// nothing uses them. The value of a `type` statement is the type that it binds. That type counts
/// as a provider does, unless it is a parameter alone.
///
/// Postcondition: a provider is given only when its text shows each lifetime of `unbound` that it
/// names. The lifetime of a reference does not print, so `GreetWith<&'a u8>` counts as another part
/// of the value.
#[cgp_fn(CanReadParameterUse)]
#[uses(
    CanListNamedParams,
    CanNameType,
    CanRecognizeRedirect,
    CanPrintTyByOwnName
)]
#[use_type(HasTyType.Ty)]
pub fn parameter_use(&self, value: Option<Ty>, unbound: &[ImplParam]) -> ParameterUse {
    let Some(value) = value else {
        return ParameterUse::Unused;
    };
    let named = self.params_named_in(value);
    let used: Vec<&ImplParam> = unbound
        .iter()
        .filter(|param| named.contains(&param.index))
        .collect();
    if used.is_empty() {
        return ParameterUse::Unused;
    }
    // A provider is a struct, and so is a redirect, which a program does not write by its name.
    if self.type_name(value).is_none() || self.is_redirect(value) {
        return ParameterUse::Value;
    }
    let provider = self.print_ty_by_own_name(value);
    let is_shown = |param: &ImplParam| {
        let mut words = provider.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '\'');
        param.kind != ParamKind::Lifetime || words.any(|word| word == param.name)
    };
    if used.into_iter().all(is_shown) {
        ParameterUse::Provider(provider)
    } else {
        ParameterUse::Value
    }
}
