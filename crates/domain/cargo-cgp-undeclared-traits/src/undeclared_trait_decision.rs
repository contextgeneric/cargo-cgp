//! Deciding which trait a body calls without declaring it (`[CGP-E030]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    BodyCall, CanFindCallTraits, CanFindProviderTrait, CanListBodyCalls, CanListBoundedTypes,
    CanListTraitParams, CanLocateDefinition, CanNameItem, CanNameTypeParam, CanReadByteRange,
    CanReadComponentKey, CanReadImplHeader, CanRecognizeMacroImpl, CanRecognizeMisusedDependency,
    CanRecognizeParam, HasBodyCallTypes, HasCallType, HasDefIdType, HasImplHeaderType, HasSpanType,
    HasTyType, ImplHeader, TraitParam, WrittenType,
};
use cgp::prelude::*;

use crate::{
    CanListTraitFunctions, CanPrintTraitBound, CanReadFixedArguments, CanReadReceiverType,
    CanRecognizeBlanketTrait, HasReceiverType, HasTraitFunctionType, ReceiverType, TraitFunction,
    UndeclaredTrait,
};

/// The trait that the call at `caret` needs and that its impl does not declare, or `None` when the
/// failure of the call has another cause. `spans` are the places that the diagnostic names.
///
/// When several calls share the caret, the last one decides. It has to be in the impl of a
/// `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`, and on the context of that impl. Its
/// [candidate traits](CandidateTraits) are then tried in order, and the first that the impl does
/// not bound the context by is the answer. A bound on another type, as in `where Friend: CanGreet`,
/// declares nothing for the context.
///
/// `Claim::Drop` when the search first reaches a consumer trait that the impl declares under its
/// provider trait. `[CGP-E037]` reports that mistake, and the call fails because of it.
#[cgp_fn]
#[uses(
    CanListBodyCalls,
    CanRecognizeMacroImpl,
    GeneratedContext,
    IsCalledOnContext,
    CandidateTraits,
    CanFindProviderTrait,
    CanRecognizeMisusedDependency,
    CanListBoundedTypes,
    CanNameItem,
    WriteUsesBound
)]
#[use_type(
    HasSpanType.Span,
    HasBodyCallTypes.{open BodyCall},
    HasTraitFunctionType.{open TraitFunction},
)]
pub fn classify_undeclared_trait(
    &self,
    caret: Span,
    spans: &[Span],
) -> Option<Claim<UndeclaredTrait>> {
    let calls: Vec<BodyCall> = self.body_calls_at(caret);
    let call = calls.last()?;
    let impl_did = call.impl_did?;
    // Only these definitions take `#[uses]`. An impl by hand, with or without `#[cgp_provider]`,
    // fixes the call with an ordinary bound.
    if !self.is_definition_impl(impl_did) {
        return None;
    }
    let (context, is_self) = self.generated_context(impl_did)?;
    let blanket_impl = is_self.then_some(impl_did);
    if !self.is_called_on_context(call, context, blanket_impl) {
        return None;
    }
    let candidates: Vec<TraitFunction> = self.candidate_traits(call, spans);
    for candidate in &candidates {
        let trait_did = candidate.trait_did;
        let provider = self.provider_trait_of(trait_did);
        if provider.is_some_and(|provider| self.names_provider_trait_in_uses(impl_did, provider)) {
            return Some(Claim::Drop);
        }
        // Declared already, so the call fails for another reason.
        if self
            .types_bounded_by(impl_did, trait_did)
            .contains(&context)
        {
            continue;
        }
        let (bound, unresolved) = self.write_uses_bound(call.call, candidate, context);
        return Some(Claim::Take(UndeclaredTrait {
            trait_name: self.item_name(trait_did),
            bound,
            unresolved,
        }));
    }
    None
}

/// The type parameter that stands for the context in the impl `impl_did` of a definition, and
/// whether it is the type that the impl is for, as in the impl of a `#[cgp_fn]`. In that of a
/// `#[cgp_impl]`, it is the first argument of the provider trait. `None` for an impl over a type of
/// the program.
#[cgp_fn]
#[uses(CanReadImplHeader, CanRecognizeParam)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasImplHeaderType.{open ImplHeader})]
pub fn generated_context(&self, impl_did: DefId) -> Option<(Ty, bool)> {
    let header: ImplHeader = self.impl_header(impl_did);
    if self.is_type_param(header.self_type) {
        return Some((header.self_type, true));
    }
    let first = header.first_argument?;
    self.is_type_param(first).then_some((first, false))
}

/// Whether `call` is on `context`. `blanket_impl` is the impl around the call when it is for the
/// context itself.
///
/// A receiver that is declared with another type needs a bound on that type, which `#[uses]` cannot
/// give. A receiver without a declared type counts as the context in a `blanket_impl` alone.
#[cgp_fn]
#[uses(CanReadReceiverType, IsNamedContext)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBodyCallTypes.{open BodyCall, open WrittenType},
    HasReceiverType.{open ReceiverType},
)]
pub fn is_called_on_context(
    &self,
    call: &BodyCall,
    context: Ty,
    blanket_impl: Option<DefId>,
) -> bool {
    if let Some(qualifier) = call.qualifier {
        return self.is_named_context(qualifier, context, blanket_impl);
    }
    let receiver: ReceiverType = self.receiver_type(call.call);
    match receiver {
        ReceiverType::Annotated(annotation) => {
            self.is_named_context(annotation, context, blanket_impl)
        }
        ReceiverType::Parameter(declared) => declared == context,
        ReceiverType::Unread => blanket_impl.is_some(),
    }
}

/// Whether `written` names `context`: a parameter of its name, as the macro writes for the `Self`
/// of a provider, or the `Self` of `blanket_impl`, the impl that is for the context itself.
#[cgp_fn]
#[uses(CanNameTypeParam, CanNameItem)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasBodyCallTypes.{open WrittenType})]
pub fn is_named_context(
    &self,
    written: WrittenType,
    context: Ty,
    blanket_impl: Option<DefId>,
) -> bool {
    match written {
        WrittenType::Param(param) => self.type_param_name(context) == Some(self.item_name(param)),
        WrittenType::ImplSelf(impl_did) => blanket_impl == Some(impl_did),
        WrittenType::Definition | WrittenType::Other => false,
    }
}

/// The traits that `call` can mean, each with its function: those that `spans` point at, or all of
/// them when the spans point at none. Consumer traits come first, and then blanket traits.
///
/// Traits of different modules can share a method's name, and rustc's note on the bound that does
/// not hold is on the definition of the one that it means.
#[cgp_fn]
#[uses(
    CanFindCallTraits,
    QualifiedCallTraits,
    CanLocateDefinition,
    CanReadByteRange
)]
#[use_type(
    HasSpanType.Span,
    HasBodyCallTypes.{open BodyCall},
    HasTraitFunctionType.{open TraitFunction},
)]
pub fn candidate_traits(&self, call: &BodyCall, spans: &[Span]) -> Vec<TraitFunction> {
    let candidates: Vec<TraitFunction> = match call.qualifier {
        None => self
            .call_traits(&call.function)
            .into_iter()
            .map(|(trait_did, function, _)| TraitFunction {
                trait_did,
                function,
                has_receiver: true,
            })
            .collect(),
        Some(_) => self.qualified_call_traits(&call.function),
    };
    let is_noted = |candidate: &&TraitFunction| {
        let definition = Self::byte_range(self.definition_span(candidate.trait_did));
        spans
            .iter()
            .any(|&span| definition.overlaps(Self::byte_range(span)))
    };
    let noted: Vec<TraitFunction> = candidates.iter().filter(is_noted).copied().collect();
    if noted.is_empty() { candidates } else { noted }
}

/// The traits whose function `name` a call `Self::name(…)` can mean: the consumer traits, and then
/// the blanket traits that are no provider trait, each in the order of
/// [`trait_functions`](CanListTraitFunctions::trait_functions). `#[uses]` never declares a provider
/// trait, whose own impl for a type parameter would pass as a blanket trait's.
#[cgp_fn]
#[uses(
    CanListTraitFunctions,
    CanFindProviderTrait,
    CanReadComponentKey,
    CanRecognizeBlanketTrait
)]
#[use_type(HasTraitFunctionType.{open TraitFunction})]
pub fn qualified_call_traits(&self, name: &str) -> Vec<TraitFunction> {
    let functions: Vec<TraitFunction> = self.trait_functions(name);
    let (mut found, others): (Vec<TraitFunction>, Vec<TraitFunction>) = functions
        .into_iter()
        .partition(|declared| self.provider_trait_of(declared.trait_did).is_some());
    found.extend(others.into_iter().filter(|declared| {
        self.component_key_of(declared.trait_did).is_none()
            && self.is_blanket_trait(declared.trait_did)
    }));
    found
}

/// The bound that `#[uses(…)]` declares for the trait of `candidate` on `context`, with the
/// arguments that `call` fixes, and the names of the parameters that stay in it for the reader to
/// replace. Such a parameter is open, or its argument holds a generic parameter, which `#[uses]`
/// cannot name.
///
/// `(None, [])` when the trait takes a lifetime or a constant, which no help writes.
#[cgp_fn]
#[uses(
    CanListTraitParams,
    CanReadFixedArguments,
    CanRecognizeParam,
    CanPrintTraitBound
)]
#[use_type(HasCallType.Call, HasTyType.Ty, HasTraitFunctionType.{open TraitFunction})]
pub fn write_uses_bound(
    &self,
    call: Call,
    candidate: &TraitFunction,
    context: Ty,
) -> (Option<String>, Vec<String>) {
    let params: Vec<TraitParam> = self.trait_params(candidate.trait_did);
    if params.iter().any(|param| !param.is_type) {
        return (None, Vec::new());
    }
    let fixed = self.fixed_arguments(call, candidate.function, &[context], candidate.has_receiver);
    let arguments: Vec<Option<Ty>> = fixed
        .into_iter()
        .map(|argument| argument.filter(|&ty| !self.holds_param(ty)))
        .collect();
    let unresolved = std::iter::zip(params, &arguments)
        .filter(|(_, argument)| argument.is_none())
        .map(|(param, _)| param.name)
        .collect();
    let bound = self.print_trait_bound(candidate.trait_did, &arguments);
    (Some(bound), unresolved)
}
