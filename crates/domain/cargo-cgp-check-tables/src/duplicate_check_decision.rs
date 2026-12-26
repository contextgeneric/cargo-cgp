//! Deciding whether two conflicting impls are an entry that a check table repeats.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanListLocalImpls, CanPrintTyWithLifetimes, CanReadByteRange, HasLocalImplType, HasSpanType,
    LocalImpl,
};
use cgp::prelude::*;

use crate::{
    CanReadCheckImpl, CanRecognizeTableCheck, CheckForm, CheckImpl, DuplicateCheck,
    HasCheckImplType,
};

/// What to make of an `E0119` whose caret is `caret`, when a check of a context stands there.
/// `None` leaves the diagnostic to the later stages.
///
/// A repeated entry gives two equal impls, so the entry is read off the check at the caret alone,
/// and the other impl of the conflict is not looked at. The answer is therefore a repeated entry
/// also where the two impls only overlap, as those of `ShowerComponent: T` and
/// `ShowerComponent: u8` do, and where the program writes the other one by hand.
///
/// Postcondition: the mistake holds the count that [`CheckImpl`] gives, which is one in both of
/// those cases. The first check at `caret` decides, in the order of
/// [`CanListLocalImpls::local_impls_at`], and any other one there is passed over.
///
/// - A check that no table gives is left. No table is then at fault.
/// - A check of a `delegate_and_check_components!` table is dropped. The entry also wires its key
///   twice, so the error restates the conflict of the wiring, which has its own.
/// - Any other check is the mistake. A table whose macro is imported under another name reads as
///   one of `check_components!`.
#[cgp_fn]
#[uses(
    CanReadByteRange,
    CanListLocalImpls,
    CanReadCheckImpl,
    CanRecognizeTableCheck,
    CanPrintTyWithLifetimes
)]
#[use_type(HasSpanType.Span, HasLocalImplType.{open LocalImpl}, HasCheckImplType.{open CheckImpl})]
pub fn classify_duplicate_check(&self, caret: Span) -> Option<Claim<DuplicateCheck>> {
    let impls: Vec<LocalImpl> = self.local_impls_at(Self::byte_range(caret));
    let check: CheckImpl = impls
        .iter()
        .find_map(|found| self.check_impl_of(found.impl_did))?;
    if !self.is_table_check(check.impl_did) {
        return None;
    }
    if check.form == Some(CheckForm::DelegateAndCheckComponents) {
        return Some(Claim::Drop);
    }
    let component = self.print_ty_with_lifetimes(check.component);
    let entry = match check.params {
        Some(params) => format!("{component}: {}", self.print_ty_with_lifetimes(params)),
        None => component,
    };
    Some(Claim::Take(DuplicateCheck {
        context: self.print_ty_with_lifetimes(check.context),
        entry,
        times: check.times,
    }))
}
