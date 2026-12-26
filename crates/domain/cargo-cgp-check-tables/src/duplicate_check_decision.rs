//! Deciding what the check of an entry conflicts with.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanListLocalImpls, CanNameItem, CanPrintTyWithLifetimes, CanReadByteRange, HasLocalImplType,
    HasSpanType, LocalImpl,
};
use cargo_cgp_signals::{conflicting_trait_in_text, conflicting_type_in_text};
use cgp::prelude::*;

use crate::{
    CanReadCheckImpl, CanRecognizeRepeatedWiring, CanRecognizeTableCheck, CheckConflict, CheckForm,
    CheckImpl, DuplicateCheck, HasCheckImplType,
};

/// What the message of an `E0119` says of the two conflicting impls, each part as the compiler
/// prints it. Every part is `None` for a message that lacks it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NamedConflict<'a> {
    /// The trait with its arguments. For a check these are its component and its parameters, as in
    /// `__CheckApp<ShowerComponent, u8>`.
    pub check_trait: Option<&'a str>,
    /// The type that both impls are for. A part that the two leave open is `_`, as in `App<_>`.
    pub context: Option<&'a str>,
}

/// What the main message `text` of an `E0119` names.
pub fn named_conflict_in_text(text: &str) -> NamedConflict<'_> {
    NamedConflict {
        check_trait: conflicting_trait_in_text(text),
        context: conflicting_type_in_text(text),
    }
}

/// The own name of the trait that is printed as `trait_ref`, without its module and its arguments.
fn own_name_of_trait(trait_ref: &str) -> Option<&str> {
    trait_ref.split('<').next()?.rsplit("::").next()
}

/// How well a check fits a [`NamedConflict`], the better the greater. An earlier field counts more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Fit {
    /// Whether the message names the check trait, by its own name.
    names_trait: bool,
    /// How well the context fits the type of the message.
    context: ContextFit,
    /// Whether the message names the component and the parameters of the check.
    names_entry: bool,
    /// Whether a table lists the entry more than once, so that it conflicts with its own repeat.
    is_repeated: bool,
}

/// How well the context of a check fits the type of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ContextFit {
    /// The message is on another type, or on none.
    Other,
    /// The two are one type with other arguments, as `App<T>` and `App<_>` are.
    SameName,
    /// The two are the same.
    Same,
}

impl ContextFit {
    /// The fit of the context that is printed as `context` with the type `named` of the message.
    fn of(context: &str, named: Option<&str>) -> Self {
        match named {
            Some(named) if named == context => ContextFit::Same,
            Some(named) if named.split('<').next() == context.split('<').next() => {
                ContextFit::SameName
            }
            _ => ContextFit::Other,
        }
    }
}

/// What to make of an `E0119` whose caret is `caret` and whose message names `conflict`, when a
/// check of a context stands there. `other` is the place of the impl that the caret's conflicts
/// with, when the diagnostic labels one. `None` leaves the diagnostic to the later stages.
///
/// Several checks can stand at `caret`, and the one that fits `conflict` best decides:
///
/// - One whose check trait has the name that the message gives comes first. The tables of one
///   module have check traits of different names, so this alone tells them apart.
/// - Of those, one whose context the message names comes before one of the same type with other
///   arguments, and that before any other. The message names `App<_>` for a check of `App<T>`.
/// - Of those, one whose component and parameters the message names comes first, then one that is
///   listed more than once, and then the first in the order of
///   [`CanListLocalImpls::local_impls_at`].
///
/// That check gives one of these answers:
///
/// - A check that no table gives is left. No table is then at fault.
/// - A check of a `delegate_and_check_components!` table whose entry is wired twice is dropped. The
///   error restates the conflict of the wiring, which has its own.
/// - Any other check is the mistake. A check of such a table can conflict while its entry is wired
///   once, as one whose `#[check_params(...)]` names a parameter twice does, and nothing else
///   reports that. A table whose macro is imported under another name reads as one of
///   `check_components!`.
///
/// Postcondition: the mistake holds [`CheckConflict::ImplByHand`] exactly when an impl of a check
/// trait that no check macro of CGP's wrote stands at `other`, also for an entry that is repeated
/// as well. Otherwise the count that [`CheckImpl`] gives tells a repeat from an overlap. So without
/// `other`, a conflict with an impl by hand reads as an overlap.
#[cgp_fn]
#[uses(
    CanReadByteRange,
    CanListLocalImpls,
    CanReadCheckImpl,
    CanRecognizeTableCheck,
    CanRecognizeRepeatedWiring,
    CanPrintTyWithLifetimes,
    CanNameItem
)]
#[use_type(HasSpanType.Span, HasLocalImplType.{open LocalImpl}, HasCheckImplType.{open CheckImpl})]
pub fn classify_duplicate_check(
    &self,
    caret: Span,
    other: Option<Span>,
    conflict: NamedConflict<'_>,
) -> Option<Claim<DuplicateCheck>> {
    let impls: Vec<LocalImpl> = self.local_impls_at(Self::byte_range(caret));
    let fit_of = |found: &LocalImpl, check: &CheckImpl| {
        let component = self.print_ty_with_lifetimes(check.component);
        let params = match check.params {
            Some(params) => self.print_ty_with_lifetimes(params),
            None => "()".to_owned(),
        };
        let args = format!("<{component}, {params}>");
        let check_trait = self.item_name(found.trait_did);
        Fit {
            names_trait: conflict
                .check_trait
                .and_then(own_name_of_trait)
                .is_some_and(|named| named == check_trait),
            context: ContextFit::of(
                &self.print_ty_with_lifetimes(check.context),
                conflict.context,
            ),
            names_entry: conflict
                .check_trait
                .is_some_and(|check_trait| check_trait.ends_with(&args)),
            is_repeated: check.times > 1,
        }
    };
    // The last of the greatest is taken, so the search runs from the last check to the first.
    let (_, check): (Fit, CheckImpl) = impls
        .iter()
        .rev()
        .filter_map(|found| {
            let check: CheckImpl = self.check_impl_of(found.impl_did)?;
            Some((fit_of(found, &check), check))
        })
        .max_by_key(|(fit, _)| *fit)?;
    if !self.is_table_check(check.impl_did) {
        return None;
    }
    let form = check.form.unwrap_or(CheckForm::CheckComponents);
    if form == CheckForm::DelegateAndCheckComponents && self.is_wired_twice(check.impl_did) {
        return Some(Claim::Drop);
    }
    let component = self.print_ty_with_lifetimes(check.component);
    let entry = match check.params {
        Some(params) => format!("{component}: {}", self.print_ty_with_lifetimes(params)),
        None => component,
    };
    let is_by_hand = |found: &LocalImpl| {
        self.check_impl_of(found.impl_did).is_some() && !self.is_table_check(found.impl_did)
    };
    let others: Vec<LocalImpl> = match other {
        Some(other) => self.local_impls_at(Self::byte_range(other)),
        None => Vec::new(),
    };
    let conflict = match check.times {
        _ if others.iter().any(is_by_hand) => CheckConflict::ImplByHand,
        0 | 1 => CheckConflict::Overlapping,
        times => CheckConflict::Repeated { times },
    };
    Some(Claim::Take(DuplicateCheck {
        context: self.print_ty_with_lifetimes(check.context),
        entry,
        form,
        conflict,
    }))
}
