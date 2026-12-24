//! Deciding whether a `for` loop in a wiring table has a key that skips the loop's variable.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/entry-generics.md`.

use cargo_cgp_facts::{
    CanDescribeKeyByOwnName, CanPrintTyByOwnName, CanRecognizeNamespace, HasSpanType,
};
use cgp::prelude::*;

use crate::{
    CanListNamedParams, CanListParamBounds, CanListParamImpls, CanReadEntryTrait,
    HasParamBoundType, HasParamImplType, LoopKeyWithoutVariable, ParamBound, ParamImpl,
    written_key,
};

/// The `for` loop that an `E0207` at `caret` is about, when the parameter there belongs to an entry
/// of a loop, or `None` when no such loop is there, which leaves the diagnostic to the later
/// stages.
///
/// `for <T, Provider> in Table { Key: Provider }` lowers to an impl of `DelegateComponent<Key>` for
/// the context, and one of `IsProviderFor`, both with the bound `T: Table<…, Delegate = Provider>`.
/// A key that does not name `T` leaves both variables unbound, and the compiler reports each.
///
/// Postcondition: the variable is a parameter that a namespace bounds and the key does not name,
/// the first one in the compiler's order of the bounds. A table that is no namespace to
/// [`CanRecognizeNamespace`] makes no loop here. The answer is `None` for a key without a wording,
/// and for an entry for every key.
///
/// The first entry that declares the parameter at `caret` decides alone. The entries of one loop
/// share the place of its variables, so a later one whose key skips the variable is not reported
/// when the first one uses it.
#[cgp_fn]
#[uses(
    CanListParamImpls,
    CanReadEntryTrait,
    CanListNamedParams,
    CanListParamBounds,
    CanRecognizeNamespace,
    CanDescribeKeyByOwnName,
    CanPrintTyByOwnName
)]
#[use_type(
    HasSpanType.Span,
    HasParamImplType.{open ParamImpl},
    HasParamBoundType.{open ParamBound},
)]
pub fn classify_loop_key_without_variable(&self, caret: Span) -> Option<LoopKeyWithoutVariable> {
    let mut impls = self.impls_with_param_at(caret).into_iter();
    let entry: ParamImpl = impls.find(|found| self.entry_trait(found.trait_did).is_some())?;
    let key = entry.first_arg?;
    let in_key = self.params_named_in(key);
    let mut bounds = self.param_bounds(entry.impl_did).into_iter();
    let variable: ParamBound = bounds
        .find(|bound| self.is_namespace(bound.trait_did) && !in_key.contains(&bound.param))?;
    let key = written_key(self.describe_key_by_own_name(key, entry.impl_did)?)?;
    Some(LoopKeyWithoutVariable {
        context: self.print_ty_by_own_name(entry.self_ty),
        variable: variable.name,
        key,
    })
}
