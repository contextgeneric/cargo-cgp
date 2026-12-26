//! Deciding whether a `#[cgp_impl]` provider names the wrong trait: the consumer trait in the
//! header, a trait that is no CGP component, or the consumer trait in an inner-provider bound.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md` for the three
//! conditions that select the user's impl and why the lower-level provider macros are not covered.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    CanFindProviderTrait, CanNameInScope, CanNameItem, CanReadByteRange, CanReadComponentKey,
    CanReadSourceText, HasDefIdType,
};
use cgp::prelude::*;

use crate::{
    ArgumentKind, BoundedType, CanListContextImpls, CgpImplMisuse, ConsumerTraitInProviderBound,
    ConsumerTraitInProviderImpl, ContextImpl, HasWrittenImplTypes, NonCgpTraitInCgpImpl, SelfType,
    WrittenBound, WrittenTrait,
};

/// A `#[cgp_impl]` provider impl that names the wrong trait: the mistake, with the places by which
/// the stage tells the precise error from the rest of the cascade that the one mistake produces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedCgpImplMisuse {
    /// The consumer/provider (or non-CGP trait) names, worded into the coded header and help.
    pub misuse: CgpImplMisuse,
    /// The misused trait's name, matched against the `E0107` whose caret lands there so that
    /// diagnostic is the one reshaped.
    pub trait_name: ByteRange,
    /// The whole impl block, matched against a sibling macro-lowering error whose caret lands
    /// *inside the impl body* (`E0186` on the method) so it is suppressed as a consequence of the
    /// one mistake. The cause of a check that fails for the wrong header alone names this impl too,
    /// which ties the check to the mistake.
    pub impl_block: ByteRange,
    /// The macro-inserted `__Context__` parameter: the `#[cgp_impl(…)]` attribute call-site every
    /// synthesized token shares. It is where the siblings landing *outside* the impl body sit
    /// (`E0425` on the missing `…Component` marker, `E0207` on the unconstrained `__Context__`), so
    /// it is the second place sibling errors are matched against.
    pub macro_call: ByteRange,
}

/// Every `#[cgp_impl]` provider impl of the crate that names the wrong trait, in the order of
/// [`CanListContextImpls`].
#[cgp_fn]
#[uses(CanListContextImpls, CgpImplMisusesOf)]
#[use_type(HasWrittenImplTypes.{open ContextImpl})]
pub fn detect_cgp_impl_misuses(&self) -> Vec<DetectedCgpImplMisuse> {
    let impls: Vec<ContextImpl> = self.context_impls();
    impls
        .iter()
        .flat_map(|context_impl| self.cgp_impl_misuses_of(context_impl))
        .collect()
}

/// The mistakes of one impl: its header's first, and then each inner-provider bound's.
///
/// Postcondition: an impl has a mistake only when it is for a struct, an enum, or a union, and the
/// program wrote the name of its trait. This leaves out the other impls that CGP's macros generate:
/// a blanket impl is for a type parameter, and the macro names the trait of a provider's
/// `IsProviderFor` impl.
#[cgp_fn]
#[uses(CanReadByteRange, ClassifyHeaderTrait, ClassifyInnerBound)]
#[use_type(HasWrittenImplTypes.{open ContextImpl, open SelfType, open WrittenTrait, open WrittenBound})]
pub fn cgp_impl_misuses_of(&self, context_impl: &ContextImpl) -> Vec<DetectedCgpImplMisuse> {
    let SelfType::Provider(_) = context_impl.self_type else {
        return Vec::new();
    };
    let Some(header) = &context_impl.header else {
        return Vec::new();
    };
    if !context_impl.is_header_written {
        return Vec::new();
    }
    let of_header = self
        .classify_header_trait(header, context_impl.impl_did)
        .map(|misuse| (misuse, header.name));
    let of_bounds = context_impl.bounds.iter().filter_map(|bound| {
        let misuse = self.classify_inner_bound(bound, context_impl.impl_did)?;
        Some((misuse, bound.bound.name))
    });
    of_header
        .into_iter()
        .chain(of_bounds)
        .map(|(misuse, name)| DetectedCgpImplMisuse {
            misuse,
            trait_name: Self::byte_range(name),
            impl_block: Self::byte_range(context_impl.span),
            macro_call: Self::byte_range(context_impl.context_param),
        })
        .collect()
}

/// The mistake of a `#[cgp_impl]` header that names `header`, by what the trait is. A consumer
/// trait pairs with a provider trait to suggest (`CGP-E032`). A trait of no component has none
/// (`CGP-E033`). The provider trait is the correct header, so the answer is then `None`. The two
/// traits of a component have the names that the module around `owner`, the impl, writes them by
/// ([`TraitNameAround`]). A trait of no component has its declared name, since the fix is there.
#[cgp_fn]
#[uses(
    CanFindProviderTrait,
    CanReadComponentKey,
    CanNameItem,
    TraitNameAround,
    WrittenArguments
)]
#[use_type(HasDefIdType.DefId, HasWrittenImplTypes.{open WrittenTrait})]
pub fn classify_header_trait(&self, header: &WrittenTrait, owner: DefId) -> Option<CgpImplMisuse> {
    if let Some(provider) = self.provider_trait_of(header.trait_did) {
        return Some(CgpImplMisuse::ConsumerTraitInProviderImpl(
            ConsumerTraitInProviderImpl {
                consumer: self.trait_name_around(header.trait_did, owner),
                provider: self.trait_name_around(provider, owner),
                arguments: self.written_arguments(header),
            },
        ));
    }
    if self.component_key_of(header.trait_did).is_some() {
        return None;
    }
    Some(CgpImplMisuse::NonCgpTraitInCgpImpl(NonCgpTraitInCgpImpl {
        trait_name: self.item_name(header.trait_did),
    }))
}

/// The mistake of a higher-order provider's inner-provider bound (typically written through
/// `#[use_provider]`, which supplies the leading context argument) that names the component's
/// *consumer* trait: the same consumer/provider confusion as the header case, in the `where` clause
/// (`CGP-E034`). Every such bound is a candidate; the `E0107` that lands on its trait name selects
/// which one is reshaped.
///
/// The bound has to have the shape that `#[use_provider]` writes, `Inner: Trait<__Context__, …>`:
/// its bounded type is a type parameter other than `__Context__`, and its trait's first argument
/// after any lifetimes is `__Context__`, where the attribute inserts it
/// (`Inner: CanRead<'a, __Context__, Source>`). A consumer trait in that shape receives the context
/// it cannot take. A bound on `__Context__` itself, as `#[uses]` writes, is a dependency of the
/// context, so a wrong argument count there is an ordinary arity slip; and a bound on an inner
/// provider whose first such argument is another type is the program's own, not the attribute's.
#[cgp_fn]
#[uses(CanFindProviderTrait, TraitNameAround, WrittenArguments)]
#[use_type(HasDefIdType.DefId, HasWrittenImplTypes.{open WrittenBound, open WrittenTrait})]
pub fn classify_inner_bound(&self, bound: &WrittenBound, owner: DefId) -> Option<CgpImplMisuse> {
    let written: &WrittenTrait = &bound.bound;
    let mut kinds = written.arguments.iter().map(|argument| argument.kind);
    let first_after_lifetimes = kinds.find(|&kind| kind != ArgumentKind::Lifetime);
    if bound.bounded != BoundedType::Param || first_after_lifetimes != Some(ArgumentKind::Context) {
        return None;
    }
    let provider = self.provider_trait_of(written.trait_did)?;
    Some(CgpImplMisuse::ConsumerTraitInProviderBound(
        ConsumerTraitInProviderBound {
            consumer: self.trait_name_around(written.trait_did, owner),
            provider: self.trait_name_around(provider, owner),
            arguments: self.written_arguments(written),
        },
    ))
}

/// The name of the trait `trait_did` for a message on the impl `owner`: the one that the module
/// around the impl has for it, which an import can change, or else that of its declaration.
#[cgp_fn]
#[uses(CanNameInScope, CanNameItem)]
#[use_type(HasDefIdType.DefId)]
pub fn trait_name_around(&self, trait_did: DefId, owner: DefId) -> String {
    self.name_in_scope(trait_did, owner)
        .unwrap_or_else(|| self.item_name(trait_did))
}

/// The generic arguments the program wrote on a trait reference, each read from its source: every
/// argument and associated item but a `__Context__` that `#[cgp_impl]` or `#[use_provider]`
/// inserted, which follows any lifetimes (`CanRead<'a, __Context__, Text>`). Empty when an
/// argument's source cannot be read, so the help names the bare trait.
#[cgp_fn]
#[uses(CanReadSourceText)]
#[use_type(HasWrittenImplTypes.{open WrittenTrait})]
pub fn written_arguments(&self, written: &WrittenTrait) -> Vec<String> {
    written
        .arguments
        .iter()
        .filter(|argument| argument.kind != ArgumentKind::Context)
        .map(|argument| self.source_text(argument.span))
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}
