//! Deciding whether `#[uses(…)]` names a provider trait (`[CGP-E037]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/trait-misuse.md`.

use cargo_cgp_facts::{CanFindConsumerTrait, CanReadByteRange, CanReadComponentKey, HasSpanType};
use cgp::prelude::*;

use crate::{
    BoundedType, CanCountTypeParams, CanListContextImpls, ContextImpl, HasWrittenImplTypes,
    ProviderTraitInUses, TraitNameAround, WrittenArguments, WrittenTrait,
};

/// The provider trait that `#[uses(…)]` names at `caret`, where an `E0107` is reported: the caret
/// is the trait name of a `where` bound on the context (`Self` or `__Context__`) of an impl a CGP
/// macro generated, the trait is a provider trait written without its context, and a consumer trait
/// pairs with it. `None` otherwise.
///
/// The compiler reports the error while it lowers the `where` clause of the impl, so the search for
/// the consumer trait leaves out the trait that the impl implements. A provider trait at the caret
/// without a consumer trait ends the search.
#[cgp_fn]
#[uses(
    CanListContextImpls,
    CanReadByteRange,
    CanReadComponentKey,
    CanCountTypeParams,
    CanFindConsumerTrait,
    TraitNameAround,
    WrittenArguments
)]
#[use_type(HasSpanType.Span, HasWrittenImplTypes.{open ContextImpl, open WrittenTrait})]
pub fn classify_provider_trait_in_uses(&self, caret: Span) -> Option<ProviderTraitInUses> {
    let caret = Self::byte_range(caret);
    let impls: Vec<ContextImpl> = self.context_impls();
    for context_impl in &impls {
        let own_trait = context_impl.header.as_ref().map(|header| header.trait_did);
        for bound in &context_impl.bounds {
            let written: &WrittenTrait = &bound.bound;
            if bound.bounded != BoundedType::Context
                || !Self::byte_range(written.name).overlaps(caret)
            {
                continue;
            }
            let provider = written.trait_did;
            let kinds = written.arguments.iter().map(|argument| argument.kind);
            let written_types = kinds.filter(|kind| kind.is_type()).count();
            if self.component_key_of(provider).is_none()
                || !lacks_only_the_context(written_types, self.type_param_count(provider))
            {
                continue;
            }
            let consumer = self.consumer_trait_of(provider, own_trait)?;
            return Some(ProviderTraitInUses {
                provider: self.trait_name_around(provider, context_impl.impl_did),
                consumer: self.trait_name_around(consumer, context_impl.impl_did),
                arguments: self.written_arguments(written),
            });
        }
    }
    None
}

/// Whether a provider trait with `type_params` type parameters, the context among them, is written
/// without the context `#[uses]` leaves out when `written` of its arguments are types: with no type
/// argument at all (rustc's missing generics), or with every type argument but the context
/// (`AreaCalculator<Rectangle>` for a generic component). Lifetimes are not counted, since the
/// context is a type. Any other count is the program's own arity mistake, or the full count a valid
/// bound.
pub fn lacks_only_the_context(written: usize, type_params: usize) -> bool {
    written == 0 || written + 1 == type_params
}
