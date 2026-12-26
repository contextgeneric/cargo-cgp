//! Deciding which inner provider a body calls without importing it (`[CGP-E031]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md`.

use cargo_cgp_facts::{
    BodyCall, CanListBodyCalls, CanListBoundedTypes, CanListTraitParams, CanNameInScope,
    CanNameItem, CanNameTypeParam, CanPrintTyByOwnName, CanReadComponentKey, CanReadImplHeader,
    CanRecognizeMacroImpl, HasBodyCallTypes, HasCallType, HasDefIdType, HasImplHeaderType,
    HasSpanType, HasTyType, ImplHeader, TraitParam, WrittenType,
};
use cgp::prelude::*;

use crate::{
    CanFindImplParam, CanListTraitFunctions, CanReadCallScope, CanReadFixedArguments,
    CanRecognizeHeldType, HasTraitFunctionType, MissingUseProvider, TraitFunction,
};

/// The type parameter that the call at `caret` takes for an inner provider, with the provider trait
/// to import it by, or `None` when the failure of the call has another cause.
///
/// When several calls share the caret, the last whose qualifier names a definition decides. That
/// qualifier has to be a type parameter other than the context of the impl, and the call in the
/// impl of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`.
///
/// In the impl of a provider, the parameter has to stand in the provider's own type, as `Inner` in
/// `Scaled<Inner>`. One that the component alone takes is the type of a value. The impl of a
/// `#[cgp_fn]` or a `#[cgp_module]` has no such type, so each of its parameters reads as an inner
/// provider, that of a value too. The parameter of a function inside an impl, or of a module's
/// function, is none of the impl's, and no attribute can bound it.
#[cgp_fn]
#[uses(
    CanListBodyCalls,
    CanRecognizeMacroImpl,
    CanReadImplHeader,
    CanReadComponentKey,
    CanNameTypeParam,
    CanNameItem,
    CalledProviderTrait,
    CanFindImplParam,
    CanRecognizeHeldType,
    CanListBoundedTypes,
    CanNameInScope,
    WriteUseProviderBound
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasImplHeaderType.{open ImplHeader},
    HasBodyCallTypes.{open BodyCall, open WrittenType},
    HasTraitFunctionType.{open TraitFunction},
)]
pub fn classify_missing_use_provider(&self, caret: Span) -> Option<MissingUseProvider> {
    let calls: Vec<BodyCall> = self.body_calls_at(caret);
    let (call, param) = calls.iter().rev().find_map(|call| match call.qualifier? {
        WrittenType::Param(param) => Some((call, Some(param))),
        WrittenType::Definition => Some((call, None)),
        WrittenType::ImplSelf(_) | WrittenType::Other => None,
    })?;
    let param: DefId = param?;
    let impl_did = call.impl_did?;
    // `#[use_provider]` goes on these definitions alone. A type parameter of an impl by hand is an
    // ordinary one.
    if !self.is_definition_impl(impl_did) {
        return None;
    }
    let header: ImplHeader = self.impl_header(impl_did);
    let inner = self.item_name(param);
    let context = self
        .component_key_of(header.trait_did)
        .and(header.first_argument);
    // The `Self` of a provider is written as this parameter, and a trait that it lacks is a
    // dependency for `#[uses]`.
    if context.and_then(|context| self.type_param_name(context)) == Some(inner.clone()) {
        return None;
    }
    let inner_type = self.impl_param(impl_did, param)?;
    if context.is_some() && !self.holds_type(header.self_type, inner_type) {
        return None;
    }
    let called: TraitFunction = self.called_provider_trait(header.trait_did, call)?;
    let bounded = self.types_bounded_by(impl_did, called.trait_did);
    // Imported already, so the call fails for another reason.
    if bounded
        .into_iter()
        .any(|ty| self.type_param_name(ty).as_ref() == Some(&inner))
    {
        return None;
    }
    let leading = context.map(|context| (inner_type, context));
    let name = self
        .name_in_scope(called.trait_did, impl_did)
        .unwrap_or_else(|| self.item_name(called.trait_did));
    let (provider_trait, unresolved) =
        self.write_use_provider_bound(call.call, &called, name, leading);
    Some(MissingUseProvider {
        inner,
        provider_trait,
        unresolved,
    })
}

/// The provider trait whose function an inner provider is called for by `call`: `own_trait`, which
/// the impl around the call implements, when it is a provider trait with that function. Otherwise
/// it is the only provider trait that has one, or the only one of several that is in scope.
#[cgp_fn]
#[uses(CanListTraitFunctions, CanReadComponentKey, CanReadCallScope)]
#[use_type(
    HasDefIdType.DefId,
    HasBodyCallTypes.{open BodyCall},
    HasTraitFunctionType.{open TraitFunction},
)]
pub fn called_provider_trait(&self, own_trait: DefId, call: &BodyCall) -> Option<TraitFunction> {
    let functions: Vec<TraitFunction> = self.trait_functions(&call.function);
    let of_providers: Vec<TraitFunction> = functions
        .into_iter()
        .filter(|declared| self.component_key_of(declared.trait_did).is_some())
        .collect();
    let mut own = of_providers.iter();
    if let Some(own) = own.find(|declared| declared.trait_did == own_trait) {
        return Some(*own);
    }
    if let [only] = of_providers[..] {
        return Some(only);
    }
    let mut in_scope = of_providers
        .into_iter()
        .filter(|declared| self.is_in_scope_at(declared.trait_did, call.call));
    let only = in_scope.next()?;
    in_scope.next().is_none().then_some(only)
}

/// The bound that `#[use_provider(…)]` writes for the provider trait of `called`, by the name
/// `name`, without the
/// context, which the attribute supplies: `AreaCalculator<Shape>`. Each further parameter has the
/// argument that `call` fixes. It may name a parameter of the impl, since the attribute stands on
/// that impl. The names of those that stay open are given beside the bound. `leading` holds the
/// inner provider and the context, in the impl of a provider.
///
/// `(None, [])` when the trait takes parameters beside the context, and one of them is a lifetime
/// or a constant, or `leading` is not given.
#[cgp_fn]
#[uses(CanListTraitParams, CanReadFixedArguments, CanPrintTyByOwnName)]
#[use_type(HasCallType.Call, HasTyType.Ty, HasTraitFunctionType.{open TraitFunction})]
pub fn write_use_provider_bound(
    &self,
    call: Call,
    called: &TraitFunction,
    name: String,
    leading: Option<(Ty, Ty)>,
) -> (Option<String>, Vec<String>) {
    let params: Vec<TraitParam> = self.trait_params(called.trait_did);
    if params.len() <= 1 {
        return (Some(name), Vec::new());
    }
    let Some((inner, context)) = leading else {
        return (None, Vec::new());
    };
    if params.iter().any(|param| !param.is_type) {
        return (None, Vec::new());
    }
    let fixed = self.fixed_arguments(call, called.function, &[inner, context], false);
    let mut unresolved = Vec::new();
    let arguments: Vec<String> = std::iter::zip(params.into_iter().skip(1), fixed)
        .map(|(param, argument)| match argument {
            Some(argument) => self.print_ty_by_own_name(argument),
            None => {
                unresolved.push(param.name.clone());
                param.name
            }
        })
        .collect();
    (
        Some(format!("{name}<{}>", arguments.join(", "))),
        unresolved,
    )
}
