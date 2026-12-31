//! Deciding which requirements of its component a provider does not declare (`[CGP-E036]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_bound_text::is_instance_over_lifetimes;
use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    CanCheckHoldsUnder, CanNameInScope, CanNameItem, CanPrintTyByOwnName, CanReadByteRange,
    CanReadComponentKey, CanReadImplHeader, CanRecognizeParam, HasDefIdType, HasImplHeaderType,
    HasSpanType, HasTyType, ImplHeader,
};
use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;
use cargo_cgp_signals::{required_impl_in_text, unmet_bound_in_text};
use cgp::prelude::*;

use crate::signals::ill_formed_type_in_text;
use crate::{
    BareUses, CanCheckBoundDeclaration, CanListContextParamImpls, CanListNamedItems,
    CanListTraitRequirements, CanPrintContextBound, CanPrintErrorBounds, ContextParamImpl,
    ErrorBound, HasDefinitionTypes, ImportableType, TraitRequirement,
};

/// A provider with the requirements that it does not declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedUndeclaredRequirement<DefId> {
    /// The name of the provider trait, as the module of the impl has it, or else as its declaration
    /// does.
    pub provider_trait: String,
    /// The provider, with its arguments.
    pub provider: String,
    /// The provider's impl.
    pub impl_did: DefId,
    /// The requirements, at least one.
    pub requirements: Vec<UnmetRequirement<DefId>>,
}

/// A requirement that a provider does not declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnmetRequirement<DefId> {
    /// The required trait.
    pub trait_did: DefId,
    /// The trait with its arguments, as a bound writes it, by the name that the module of the impl
    /// has for it, or else by its public one.
    pub bound: String,
    /// The name of the abstract type that the trait declares, when `#[use_type]` can import it.
    pub type_name: Option<String>,
    /// The places where the provider writes that type by its bare name, which the import fixes.
    pub bare_uses: Vec<ByteRange>,
    /// The bounds that the declaration makes hold, as the compiler's errors write them.
    pub error_bounds: Vec<ErrorBound>,
    /// Whether an attribute can hold `bound`, apart from the names in it.
    pub is_declarable: bool,
    /// What `bound` names, its trait first, each with the name that stands in it.
    pub named_items: Vec<(String, DefId)>,
}

/// The provider at `caret` with the requirements of its component that it does not declare, or
/// `None` when the bound that fails there has another cause.
///
/// Of the [impls at the caret](ContextImplsAt), the first that is a provider's decides: the impl of
/// a provider trait, for a type of its own, over a context that is a parameter.
#[cgp_fn]
#[uses(
    ContextImplsAt,
    CanReadImplHeader,
    CanReadComponentKey,
    CanRecognizeParam,
    UnmetRequirements,
    CanNameInScope,
    CanNameItem,
    CanPrintTyByOwnName
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasImplHeaderType.{open ImplHeader},
    HasDefinitionTypes.{open ContextParamImpl},
)]
pub fn classify_undeclared_requirement(
    &self,
    caret: Span,
) -> Option<DetectedUndeclaredRequirement<DefId>> {
    let at_caret: Vec<ContextParamImpl> = self.context_impls_at(caret);
    let (provider, header, context) = at_caret.into_iter().find_map(|found| {
        let header: ImplHeader = self.impl_header(found.impl_did);
        if self.component_key_of(header.trait_did).is_none() || self.is_type_param(header.self_type)
        {
            return None;
        }
        let context = header.first_argument.filter(|&ty| self.is_type_param(ty))?;
        Some((found, header, context))
    })?;
    let requirements = self.unmet_requirements(provider.impl_did, context);
    if requirements.is_empty() {
        return None;
    }
    Some(DetectedUndeclaredRequirement {
        provider_trait: self
            .name_in_scope(header.trait_did, provider.impl_did)
            .unwrap_or_else(|| self.item_name(header.trait_did)),
        provider: self.print_ty_by_own_name(header.self_type),
        impl_did: provider.impl_did,
        requirements,
    })
}

/// The impls with the parameter `__Context__` that an error at `caret` can be about, in the order
/// of the program.
///
/// Outside of every method's body, these are the impls with the caret in their text or on the call
/// of the macro behind them. The body of a method can hold a definition of its own, whose errors
/// are not about the impl around it. In a body, the impls that stand in it with the caret go first
/// therefore, and without one it is the impl of the innermost body. A copy of the impl without its
/// methods, which a macro can write for the same text, does not count there.
#[cgp_fn]
#[uses(CanListContextParamImpls, CanReadByteRange)]
#[use_type(HasSpanType.Span, HasDefinitionTypes.{open ContextParamImpl})]
pub fn context_impls_at(&self, caret: Span) -> Vec<ContextParamImpl> {
    let caret = Self::byte_range(caret);
    let impls: Vec<ContextParamImpl> = self.context_param_impls();
    let bodies = impls.iter().flat_map(|found| &found.method_bodies);
    let innermost = bodies
        .copied()
        .filter(|body| body.contains(caret))
        .min_by_key(|body| body.hi - body.lo);
    let stands_with_caret = |found: &&ContextParamImpl| {
        let is_in_text = found.range.contains(caret);
        let place = if is_in_text {
            found.range
        } else {
            found.context_param
        };
        (is_in_text || place.overlaps(caret)) && innermost.is_none_or(|body| body.contains(place))
    };
    let standing: Vec<ContextParamImpl> = impls.iter().filter(stands_with_caret).cloned().collect();
    let Some(innermost) = innermost.filter(|_| standing.is_empty()) else {
        return standing;
    };
    let has_innermost = |found: &ContextParamImpl| found.method_bodies.contains(&innermost);
    impls.into_iter().filter(has_innermost).collect()
}

/// The bounds on `context` that the trait of the impl `impl_did` requires and that do not hold
/// under the impl's own declarations, in the order of
/// [`trait_requirements`](CanListTraitRequirements::trait_requirements). One that the trait has
/// more than once is listed once, at its first place. Two bounds that only read alike, such as
/// those by two traits of one name, are both listed.
#[cgp_fn]
#[uses(
    CanListTraitRequirements,
    CanCheckHoldsUnder,
    CanPrintContextBound,
    CanPrintErrorBounds,
    CanCheckBoundDeclaration,
    CanListNamedItems,
    CanNameInScope,
    ImportableType,
    BareUses
)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasDefinitionTypes.{open TraitRequirement})]
pub fn unmet_requirements(&self, impl_did: DefId, context: Ty) -> Vec<UnmetRequirement<DefId>> {
    let requirements: Vec<TraitRequirement> = self.trait_requirements(impl_did);
    let unmet = requirements
        .into_iter()
        .filter(|required| {
            required.bounded == context && !self.holds_under(required.obligation, impl_did)
        })
        .map(|required| {
            let name = self.name_in_scope(required.trait_did, impl_did);
            let type_name = self.importable_type(required.trait_did);
            let bare_uses = type_name
                .as_ref()
                .map_or(Vec::new(), |name| self.bare_uses(impl_did, name));
            UnmetRequirement {
                trait_did: required.trait_did,
                bound: self.print_context_bound(required.obligation, context, name.as_deref()),
                type_name,
                bare_uses,
                error_bounds: self.error_bounds(required.obligation, impl_did),
                is_declarable: self.is_declarable(required.obligation, impl_did),
                named_items: self.named_items(required.obligation, name.as_deref()),
            }
        });
    let mut listed = Vec::new();
    for required in unmet {
        // The error's text of a bound has the path of each name that is not the only one.
        if !listed.contains(&required) {
            listed.push(required);
        }
    }
    listed
}

/// Whether one name stands for two items in the bounds of `requirements`, such as `Red` in
/// `TagFor<Red>` and `TagFor<Red>` for the `Red` of two modules. The bounds do not compile together
/// then.
pub fn share_a_name<DefId: PartialEq>(requirements: &[UnmetRequirement<DefId>]) -> bool {
    let named = || requirements.iter().flat_map(|unmet| &unmet.named_items);
    named().any(|(name, item)| named().any(|(other, of)| other == name && of != item))
}

/// Whether the message `text` of an error is about a bound that the declaration of one of
/// `requirements` makes hold.
///
/// The main message of an error names the bound that fails, and each note above it a bound that
/// fails for that reason. A missing getter fails at its field, so the getter stands in a note
/// alone. A requirement over every lifetime makes the bound hold for each one of them. An error on
/// another bound of the context has no such message, also one on the same trait with other
/// arguments.
pub fn names_requirement_text<DefId>(text: &str, requirements: &[UnmetRequirement<DefId>]) -> bool {
    let mut declared = requirements.iter().flat_map(|unmet| &unmet.error_bounds);
    if let Some(bound) = unmet_bound_in_text(text) {
        return declared.any(|declared| is_instance_over_lifetimes(bound, &declared.bound));
    }
    required_impl_in_text(text).is_some_and(|(for_type, trait_path)| {
        for_type == CGP_IMPL_CONTEXT_PARAM
            && declared.any(|declared| is_instance_over_lifetimes(trait_path, &declared.trait_path))
    })
}

/// Whether `text` says that a type is not well-formed, and the declarations of `requirements` make
/// it so: the type holds one that the required traits give, and names the context nowhere else.
///
/// A type such as `(Named<__Context__>, <__Context__ as HasErrorType>::Error)` may have a second
/// fault, on `Named`, so it does not count. A fault in a part that does not name the context is not
/// seen here.
pub fn is_ill_formed_by_requirements<DefId>(
    text: &str,
    requirements: &[UnmetRequirement<DefId>],
) -> bool {
    let Some(ty) = ill_formed_type_in_text(text) else {
        return false;
    };
    let bounds = requirements.iter().flat_map(|unmet| &unmet.error_bounds);
    let mut given: Vec<&str> = bounds
        .flat_map(|bound| bound.types.iter().map(String::as_str))
        .collect();
    // A type can stand in the arguments of another one, which has to go as a whole first.
    given.sort_by_key(|ty| std::cmp::Reverse(ty.len()));
    let mut rest = ty.to_owned();
    for given in given {
        rest = without_type(&rest, given);
    }
    rest != ty && !rest.contains(CGP_IMPL_CONTEXT_PARAM)
}

/// `text` with `_` for each place of the type `ty`. A longer name that starts with that of `ty` is
/// another type.
fn without_type(text: &str, ty: &str) -> String {
    let mut parts = text.split(ty);
    let mut rest = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let goes_on = part.starts_with(|next: char| next == '_' || next.is_alphanumeric());
        rest.push_str(if goes_on { ty } else { "_" });
        rest.push_str(part);
    }
    rest
}
