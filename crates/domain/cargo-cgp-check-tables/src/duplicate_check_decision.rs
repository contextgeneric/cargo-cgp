//! Deciding what the check of an entry conflicts with.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/check-tables.md`.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanListLocalImpls, CanNameItem, CanPrintTyWithLifetimes, CanReadByteRange, HasDefIdType,
    HasLocalImplType, HasSpanType, LocalImpl,
};
use cargo_cgp_signals::{conflicting_trait_in_text, conflicting_type_in_text, own_name_of_trait};
use cgp::prelude::*;

use crate::{
    CanReadCheckImpl, CanRecognizeRepeatedWiring, CheckConflict, CheckForm, CheckImpl,
    DuplicateCheck, HasCheckImplType,
};

/// What the message of an `E0119` says of the two conflicting impls, each part as the compiler
/// prints it. Every part is `None` for a message that lacks it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NamedConflict<'a> {
    /// The trait with its arguments. For a check these are its component and its parameters, as in
    /// `__CheckApp<ShowerComponent, u8>`, with the context between them for the check of a
    /// provider.
    pub check_trait: Option<&'a str>,
    /// The type that both impls are for, the context or the provider. A part that the two leave
    /// open is `_`, as in `App<_>`.
    pub checked: Option<&'a str>,
}

/// What the main message `text` of an `E0119` names.
pub fn named_conflict_in_text(text: &str) -> NamedConflict<'_> {
    NamedConflict {
        check_trait: conflicting_trait_in_text(text),
        checked: conflicting_type_in_text(text),
    }
}

/// How well a check fits a [`NamedConflict`], the better the greater. An earlier field counts more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Fit {
    /// Whether the message names the check trait, by its own name.
    names_trait: bool,
    /// How well the context, or the provider that is checked, fits the type of the message.
    checked: TypeFit,
    /// How well the component of the check fits the one that the message names.
    component: TypeFit,
    /// Whether the message names the parameters of the check.
    names_params: bool,
    /// Whether a table lists the entry more than once, so that it conflicts with its own repeat.
    is_repeated: bool,
}

/// How well a type of a check fits a type of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TypeFit {
    /// The message is on another type, or on none.
    Other,
    /// The two are one type with other arguments, as `App<T>` and `App<_>` are.
    SameName,
    /// The two are the same.
    Same,
}

impl TypeFit {
    /// The fit of the type that is printed as `checked` with the type `named` of the message.
    fn of(checked: &str, named: Option<&str>) -> Self {
        match named {
            Some(named) if named == checked => TypeFit::Same,
            Some(named) if named.split('<').next() == checked.split('<').next() => {
                TypeFit::SameName
            }
            _ => TypeFit::Other,
        }
    }
}

/// How well `check`, of the check trait `trait_did`, fits what a message names. Its types are
/// compared as the compiler prints them, with their lifetimes.
#[cgp_fn]
#[uses(CanPrintTyWithLifetimes, CanNameItem)]
#[use_type(HasDefIdType.DefId, HasCheckImplType.{open CheckImpl})]
fn fit_of_check(&self, trait_did: DefId, check: &CheckImpl, conflict: NamedConflict<'_>) -> Fit {
    let component = self.print_ty_with_lifetimes(check.component);
    let params = match check.params {
        Some(params) => self.print_ty_with_lifetimes(params),
        None => "()".to_owned(),
    };
    let checked = self.print_ty_with_lifetimes(check.provider.unwrap_or(check.context));
    let check_trait = conflict.check_trait.unwrap_or_default();
    let (_, args) = check_trait.split_once('<').unwrap_or_default();
    Fit {
        names_trait: own_name_of_trait(check_trait) == Some(&*self.item_name(trait_did)),
        checked: TypeFit::of(&checked, conflict.checked),
        component: if args.starts_with(&format!("{component}, ")) {
            TypeFit::Same
        } else {
            // The arguments of a key can hold commas, so its name alone is read here.
            TypeFit::of(&component, args.split(['<', ',']).next())
        },
        names_params: args.ends_with(&format!(", {params}>")),
        is_repeated: check.times > 1,
    }
}

/// What to make of an `E0119` whose caret is `caret` and whose message names `conflict`, when a
/// check stands there. `other` is the place of the impl that the caret's conflicts
/// with, when the diagnostic labels one. `None` leaves the diagnostic to the later stages.
///
/// Several checks can stand at `caret`, and the one that fits `conflict` best decides:
///
/// - One whose check trait has the name that the message gives comes first. The tables of one
///   module have check traits of different names, so this alone tells them apart.
/// - Of those, one whose context the message names comes before one of the same type with other
///   arguments, and that before any other. The message names `App<_>` for a check of `App<T>`. In a
///   table with `#[check_providers]`, the provider takes the place of the context.
/// - Of those, one whose component the message names comes first, then one of the same component
///   with another key, as `KeyedComponent<T>` for `KeyedComponent<u8>`. Next come one whose
///   parameters the message names, then one that is listed more than once, and then the first in
///   the order of [`CanListLocalImpls::local_impls_at`]. The context of a provider's check does
///   not count, since the message writes `App<u8>` for one of `App<T>` where the two impls
///   overlap there.
///
/// That check gives one of these answers. A mistake comes with the check trait of its table:
///
/// - A check that no table gives is left. No table is then at fault.
/// - A check of a `delegate_and_check_components!` table whose entry is wired twice is dropped. The
///   error restates the conflict of the wiring, which has its own.
/// - Any other check is the mistake. A check of such a table can conflict while its entry is wired
///   once, as one whose `#[check_params(...)]` names a parameter twice does, and nothing else
///   reports that.
/// - A check of a provider that conflicts with one at another mention of a provider is the mistake
///   when the two name one provider, and is left when they only overlap, as `Greet<T>` and
///   `Greet<u8>` do. For one that overlaps another check, the mistake leaves out each part that the
///   message names otherwise: the parameters, as `(u8, u8)` for `(T, u8)` and `(u8, U)`, and the
///   arguments of the key with them.
///
/// Postcondition: the mistake holds [`CheckConflict::ImplByHand`] exactly when an impl of a check
/// trait that no check macro of CGP's wrote stands at `other`, also for an entry that is repeated
/// as well. Otherwise the place of a provider tells one that is named twice, and the count that
/// [`CheckImpl`] gives tells a repeat from an overlap. So without `other`, a conflict with an impl
/// by hand reads as an overlap, and one with another provider as one of two entries.
#[cgp_fn]
#[uses(
    FitOfCheck,
    CanReadByteRange,
    CanListLocalImpls,
    CanReadCheckImpl,
    CanRecognizeRepeatedWiring,
    CanPrintTyWithLifetimes
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasLocalImplType.{open LocalImpl},
    HasCheckImplType.{open CheckImpl},
)]
pub fn classify_duplicate_check(
    &self,
    caret: Span,
    other: Option<Span>,
    conflict: NamedConflict<'_>,
) -> Option<Claim<(DefId, DuplicateCheck)>> {
    let impls: Vec<LocalImpl> = self.local_impls_at(Self::byte_range(caret));
    // The last of the greatest is taken, so the search runs from the last check to the first.
    let (fit, check): (Fit, CheckImpl) = impls
        .iter()
        .rev()
        .filter_map(|found| {
            let check: CheckImpl = self.check_impl_of(found.impl_did)?;
            let fit = self.fit_of_check(found.trait_did, &check, conflict);
            Some((fit, check))
        })
        .max_by_key(|(fit, _)| *fit)?;
    let form = check.form.clone()?;
    if form == CheckForm::DelegateAndCheckComponents && self.is_wired_twice(check.impl_did) {
        return Some(Claim::Drop);
    }
    let component = self.print_ty_with_lifetimes(check.component);
    // Every entry stands at the place of a provider, so the first one of this component can be of a
    // check that overlaps nothing.
    let is_uncertain = check.provider.is_some() && check.times <= 1;
    let entry = match check.params {
        _ if is_uncertain && fit.component != TypeFit::Same => {
            component.split('<').next().unwrap_or(&component).to_owned()
        }
        Some(params) if !is_uncertain || fit.names_params => {
            format!("{component}: {}", self.print_ty_with_lifetimes(params))
        }
        _ => component,
    };
    let others: Vec<CheckImpl> = match other {
        Some(other) => self
            .local_impls_at(Self::byte_range(other))
            .iter()
            .filter_map(|found| self.check_impl_of(found.impl_did))
            .collect(),
        None => Vec::new(),
    };
    let is_by_hand = others.iter().any(|other| other.form.is_none());
    if let Some(provider) = check.provider
        && !is_by_hand
        && other.is_some_and(|other| Self::byte_range(other) != Self::byte_range(caret))
    {
        // The checks of one mention of a provider share its place, so these are of two mentions.
        let is_repeated = others.iter().any(|other| other.provider == check.provider);
        return is_repeated.then(|| {
            let mistake = DuplicateCheck {
                context: self.print_ty_with_lifetimes(check.context),
                entry: self.print_ty_with_lifetimes(provider),
                form,
                conflict: CheckConflict::RepeatedProvider,
            };
            Claim::Take((check.check_trait, mistake))
        });
    }
    let conflict = match check.times {
        _ if is_by_hand => CheckConflict::ImplByHand,
        0 | 1 => CheckConflict::Overlapping,
        times => CheckConflict::Repeated { times },
    };
    let mistake = DuplicateCheck {
        context: self.print_ty_with_lifetimes(check.context),
        entry,
        form,
        conflict,
    };
    Some(Claim::Take((check.check_trait, mistake)))
}
