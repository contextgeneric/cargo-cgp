//! Deciding whether a `for` loop in a wiring table has a key that skips the loop's variable.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_facts::{
    CanDescribeKeyByOwnName, CanPrintTyByOwnName, CanRecognizeNamespace, HasDefIdType, HasSpanType,
};
use cgp::prelude::*;

use crate::{
    CanConfirmRegistration, CanDescribeNamespaceByOwnName, CanListNamedParams, CanListParamBounds,
    CanListParamImpls, CanReadEntryTrait, EntryTable, HasParamBoundType, HasParamImplType,
    LoopKeyWithoutVariable, ParamBound, ParamImpl, written_key,
};

/// The `for` loop that an `E0207` at `caret` is about, when the parameter there belongs to an entry
/// of a loop, with the impl of that entry, or `None` when no such loop is there, which leaves the
/// diagnostic to the later stages.
///
/// `for <T, Provider> in Table { Key: Provider }` lowers to an impl of `DelegateComponent<Key>` for
/// the context, and one of `IsProviderFor`, both with the bound `T: Table<…, Delegate = Provider>`.
/// In a `cgp_namespace!` body it lowers to an impl of the namespace for the key, with that bound.
/// A key that does not name `T` leaves both variables unbound, and the compiler reports each.
///
/// Postcondition: the variable is a parameter that a namespace bounds and the key does not name,
/// the first one in the compiler's order of the bounds. A table that is no namespace to
/// [`CanRecognizeNamespace`] makes no loop here. The answer is `None` for a key without a wording,
/// and for an entry for every key. A registration that a
/// `#[default_impl]` writes is no entry of a loop, though it copies the bounds of its provider.
///
/// The entries of one loop share the place of its variables, and so do the loops that one macro of
/// the program writes for several contexts. Each such entry is tried in the order of
/// [`CanListParamImpls`], and the first that gives a mistake is the one reported. An entry that
/// uses the variable, or that skips it under a key without a wording, does not end the search.
#[cgp_fn]
#[uses(
    CanListParamImpls,
    CanReadEntryTrait,
    CanListNamedParams,
    CanListParamBounds,
    CanRecognizeNamespace,
    CanConfirmRegistration,
    CanDescribeKeyByOwnName,
    CanDescribeNamespaceByOwnName,
    CanPrintTyByOwnName
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasParamImplType.{open ParamImpl},
    HasParamBoundType.{open ParamBound},
)]
pub fn classify_loop_key_without_variable(
    &self,
    caret: Span,
) -> Option<(DefId, LoopKeyWithoutVariable)> {
    let impls: Vec<ParamImpl> = self.impls_with_param_at(caret);
    impls.iter().find_map(|entry| {
        // The trait of a wiring table has the form of a namespace too, so it is told apart first.
        let in_context = self.entry_trait(entry.trait_did).is_some();
        if !in_context
            && (!self.is_namespace(entry.trait_did) || self.is_registration(entry, &impls))
        {
            return None;
        }
        // A context's entry is for the context, and names its key as the trait's argument. A
        // namespace's entry is for the key.
        let key = if in_context {
            entry.first_arg?
        } else {
            entry.self_ty
        };
        let in_key = self.params_named_in(key);
        let mut bounds = self.param_bounds(entry.impl_did).into_iter();
        let variable: ParamBound = bounds
            .find(|bound| self.is_namespace(bound.trait_did) && !in_key.contains(&bound.param))?;
        let key = written_key(self.describe_key_by_own_name(key, entry.impl_did)?)?;
        let table = if in_context {
            EntryTable::Context(self.print_ty_by_own_name(entry.self_ty))
        } else {
            EntryTable::Namespace(self.describe_namespace_by_own_name(entry.impl_did))
        };
        let mistake = LoopKeyWithoutVariable {
            table,
            variable: variable.name,
            key,
        };
        Some((entry.impl_did, mistake))
    })
}
