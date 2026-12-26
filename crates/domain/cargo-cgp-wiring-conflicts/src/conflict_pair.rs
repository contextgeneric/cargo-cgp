//! Choosing the two impls that a conflict is about.

use cargo_cgp_facts::{CanPrintTy, HasLocalImplType, HasSpanType, LocalImpl};
use cgp::prelude::*;

use crate::{CanCompareMacroCalls, CanRecognizeImplOverlap};

/// The two impls that conflict, the earlier one first, of those `at_caret` and those `elsewhere`,
/// at the other places that the error marks. `caret` is the place of the error's own mark, which
/// the compiler puts on the later of the two, and `conflicting` is the type that the error says
/// both impls are for, when it names one.
///
/// A macro of the program writes all of its impls at one place, so each place can hold several.
/// With impls `elsewhere`, the earlier one is of those. Without any, the two are at the caret,
/// where the compiler then puts both of its marks.
///
/// Postcondition: a pair that overlaps comes before one that does not. Of two alike in that, the
/// one whose later impl comes from the macro call of `caret` comes first, then the one with an impl
/// for `conflicting`, and then the one that is first in the order of the lists, by its earlier impl
/// and then by the later one. So where one call writes two pairs for one type, the first is given
/// for the errors of both. A pair at the caret alone is given only when it overlaps, since impls
/// that a macro writes for two contexts stand there without a conflict.
#[cgp_fn(CanChooseConflictingPair)]
#[uses(CanRecognizeImplOverlap, CanCompareMacroCalls, CanPrintTy)]
#[use_type(HasSpanType.Span, HasLocalImplType.{open LocalImpl})]
pub fn conflicting_pair(
    &self,
    caret: Span,
    at_caret: &[LocalImpl],
    elsewhere: &[LocalImpl],
    conflicting: Option<&str>,
) -> Option<(LocalImpl, LocalImpl)> {
    let is_at_one_place = elsewhere.is_empty();
    let pairs: Vec<(LocalImpl, LocalImpl)> = if is_at_one_place {
        let earlier = at_caret.iter().enumerate();
        earlier
            .flat_map(|(place, &one)| at_caret[place + 1..].iter().map(move |&other| (one, other)))
            .collect()
    } else {
        let earlier = elsewhere.iter();
        earlier
            .flat_map(|&one| at_caret.iter().map(move |&other| (one, other)))
            .collect()
    };
    let is_named = |found: &LocalImpl| {
        conflicting.is_some_and(|conflicting| self.print_ty(found.self_ty) == conflicting)
    };
    // The last of the greatest is taken, so the search runs from the last pair to the first.
    let (fit, one, other) = pairs
        .into_iter()
        .rev()
        .map(|(one, other)| {
            let overlaps = self.do_impls_overlap(one.impl_did, other.impl_did);
            let is_of_call = self.is_of_same_call(other.impl_did, caret);
            let is_named = is_named(&one) || is_named(&other);
            ((overlaps, is_of_call, is_named), one, other)
        })
        .max_by_key(|(fit, _, _)| *fit)?;
    (fit.0 || !is_at_one_place).then_some((one, other))
}
