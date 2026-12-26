//! Deciding which trait a body calls without declaring it (`[CGP-E030]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    BodyCall, CanFindCallTraits, CanFindProviderTrait, CanListBodyCalls, CanListBoundedTypes,
    CanListTraitParams, CanLocateDefinition, CanNameInScope, CanNameItem, CanNameTypeParam,
    CanReadByteRange, CanReadComponentKey, CanReadImplHeader, CanRecognizeMacroImpl,
    CanRecognizeMisusedDependency, CanRecognizeParam, HasBodyCallTypes, HasDefIdType,
    HasImplHeaderType, HasSpanType, HasTyType, ImplHeader, TraitParam, WrittenType,
};
use cgp::prelude::*;

use crate::{
    CanListTraitFunctions, CanPrintTraitBound, CanReadCallScope, CanReadFixedArguments,
    CanReadReceiverType, CanRecognizeBlanketTrait, HasReceiverType, HasTraitFunctionType,
    ReceiverType, TraitFunction, UndeclaredTrait,
};

/// The trait that the call at `caret` needs and that its impl does not declare, or `None` when the
/// failure of the call has another cause. `receiver` is the type that the compiler gives the
/// receiver, or the type before the `::` of a call by path, as its message writes it without the
/// references and the pointers around it. `spans` are the places that the diagnostic names.
///
/// The call has to be on the context of its impl, as [`CallOnContext`] finds it. Its [candidate
/// traits](CandidateTraits) are then tried in order, and the first that the impl does not bound the
/// context by is the answer. A bound on another type, as in `where Friend: CanGreet`, declares
/// nothing for the context.
///
/// `Claim::Drop` when the search first reaches a consumer trait that the impl declares under its
/// provider trait. `[CGP-E037]` reports that mistake, and the call fails because of it.
#[cgp_fn]
#[uses(
    CallOnContext,
    CandidateTraits,
    CanFindProviderTrait,
    CanRecognizeMisusedDependency,
    CanListBoundedTypes,
    CanNameInScope,
    CanNameItem,
    WriteUsesBound
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBodyCallTypes.{open BodyCall},
    HasTraitFunctionType.{open TraitFunction},
)]
pub fn classify_undeclared_trait(
    &self,
    caret: Span,
    receiver: &str,
    spans: &[Span],
) -> Option<Claim<UndeclaredTrait>> {
    let found: (BodyCall, DefId, Ty) = self.call_on_context(caret, receiver)?;
    let (call, impl_did, context) = found;
    let candidates: Vec<TraitFunction> = self.candidate_traits(&call, spans);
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
        let name = self.name_in_scope(trait_did, impl_did);
        let (bound, unresolved) = self.write_uses_bound(&call, candidate, context, name.as_deref());
        return Some(Claim::Take(UndeclaredTrait {
            trait_name: name.unwrap_or_else(|| self.item_name(trait_did)),
            bound,
            unresolved,
        }));
    }
    None
}

/// The call at `caret` on the context of its impl, with that impl and the context, or `None` when
/// `receiver`, the type that the compiler's message names, is not the context of a call there. The
/// call has to be in the impl of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]`. The context
/// is known by the name of its parameter.
///
/// Several calls share the caret where a macro writes them, and the message is then about one of
/// them. A call whose receiver is declared as the context comes before one whose receiver nothing
/// declares, and that one before a call on another type. Of two that are alike, the last one is
/// taken.
#[cgp_fn]
#[uses(
    CanListBodyCalls,
    CanRecognizeMacroImpl,
    GeneratedContext,
    CanNameTypeParam,
    DeclaredReceiver
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBodyCallTypes.{open BodyCall},
)]
pub fn call_on_context(&self, caret: Span, receiver: &str) -> Option<(BodyCall, DefId, Ty)> {
    let calls: Vec<BodyCall> = self.body_calls_at(caret);
    calls
        .into_iter()
        .filter_map(|call| {
            let impl_did = call.impl_did?;
            // Only these definitions take `#[uses]`. An impl by hand, with or without
            // `#[cgp_provider]`, fixes the call with an ordinary bound.
            if !self.is_definition_impl(impl_did) {
                return None;
            }
            let (context, is_self) = self.generated_context(impl_did)?;
            if self.type_param_name(context).as_deref() != Some(receiver) {
                return None;
            }
            let blanket_impl = is_self.then_some(impl_did);
            let declared = self.declared_receiver(&call, context, blanket_impl);
            Some((declared, (call, impl_did, context)))
        })
        .max_by_key(|(declared, _)| *declared)
        .map(|(_, found)| found)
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

/// What the program declares the receiver of a call as, from the least to the most likely to be the
/// one that a message on the context is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeclaredAs {
    /// Another type than the context.
    Another,
    /// Nothing, as for the result of another call.
    Unread,
    /// The context.
    Context,
}

/// What `call` declares its receiver as, or names before the `::` of a call by path. `blanket_impl`
/// is the impl around the call when it is for the context itself.
#[cgp_fn]
#[uses(CanReadReceiverType, IsNamedContext)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBodyCallTypes.{open BodyCall, open WrittenType},
    HasReceiverType.{open ReceiverType},
)]
pub fn declared_receiver(
    &self,
    call: &BodyCall,
    context: Ty,
    blanket_impl: Option<DefId>,
) -> DeclaredAs {
    let is_context = if let Some(qualifier) = call.qualifier {
        self.is_named_context(qualifier, context, blanket_impl)
    } else {
        let receiver: ReceiverType = self.receiver_type(call.call);
        match receiver {
            ReceiverType::Annotated(annotation) => {
                self.is_named_context(annotation, context, blanket_impl)
            }
            ReceiverType::Parameter(declared) => declared == context,
            ReceiverType::Unread => return DeclaredAs::Unread,
        }
    };
    if is_context {
        DeclaredAs::Context
    } else {
        DeclaredAs::Another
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

/// The traits that `call` can mean, each with its function. Consumer traits come first, and then
/// blanket traits.
///
/// Traits of different modules can share a method's name. Those in scope at the call are meant, or
/// all of them when none is. Of these, the ones that `spans` point at are meant, or all of them
/// when the spans point at none, since rustc's note on a bound that does not hold is on the
/// definition of the trait that has it.
#[cgp_fn]
#[uses(
    CanFindCallTraits,
    QualifiedCallTraits,
    CanReadCallScope,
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
    let in_scope = |candidate: &&TraitFunction| self.is_in_scope_at(candidate.trait_did, call.call);
    narrowed(narrowed(candidates, in_scope), is_noted)
}

/// The items of `candidates` that `accepts` takes, in their order, or all of them when it takes
/// none.
fn narrowed<Item: Copy>(candidates: Vec<Item>, accepts: impl Fn(&&Item) -> bool) -> Vec<Item> {
    let accepted: Vec<Item> = candidates.iter().filter(accepts).copied().collect();
    if accepted.is_empty() {
        candidates
    } else {
        accepted
    }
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

/// The bound that `#[uses(…)]` declares for the trait of `candidate` on `context`, by the `name`
/// that the module has for the trait, with the
/// arguments that `call` fixes, and the names of the parameters that stay in it for the reader to
/// replace. Such a parameter is open, or its argument holds a generic parameter. `#[uses]` can name
/// one of the impl, and not one of a method, and the two are not told apart here.
///
/// A call by a path, as `Self::format(self, 1)`, writes the receiver of a method as its first
/// argument, and a method call does not.
///
/// `(None, [])` when the trait takes a lifetime or a constant, which no help writes.
#[cgp_fn]
#[uses(
    CanListTraitParams,
    CanReadFixedArguments,
    CanRecognizeParam,
    CanPrintTraitBound
)]
#[use_type(
    HasTyType.Ty,
    HasBodyCallTypes.{open BodyCall},
    HasTraitFunctionType.{open TraitFunction},
)]
pub fn write_uses_bound(
    &self,
    call: &BodyCall,
    candidate: &TraitFunction,
    context: Ty,
    name: Option<&str>,
) -> (Option<String>, Vec<String>) {
    let params: Vec<TraitParam> = self.trait_params(candidate.trait_did);
    if params.iter().any(|param| !param.is_type) {
        return (None, Vec::new());
    }
    let skips_receiver = candidate.has_receiver && call.qualifier.is_none();
    let fixed = self.fixed_arguments(call.call, candidate.function, &[context], skips_receiver);
    let arguments: Vec<Option<Ty>> = fixed
        .into_iter()
        .map(|argument| argument.filter(|&ty| !self.holds_param(ty)))
        .collect();
    let unresolved = std::iter::zip(params, &arguments)
        .filter(|(_, argument)| argument.is_none())
        .map(|(param, _)| param.name)
        .collect();
    let bound = self.print_trait_bound(candidate.trait_did, name, &arguments);
    (Some(bound), unresolved)
}
