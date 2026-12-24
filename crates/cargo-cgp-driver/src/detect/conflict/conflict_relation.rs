//! Deciding how two conflicting entries relate, by what each maps the key to.

use cargo_cgp_facts::{
    CanDescribeKey, CanPrintTy, CanReadComponentParams, CanReadDelegate, CanReadJoinedDelegate,
    CanReadRedirect, HasDefIdType, HasTyType,
};
use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, OverlappingWiring, RedirectCollision, WiringConflict,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::detect::conflict::{
    CanCompareKeys, CanRecognizeParam, ConflictSide, HasConflictSideType,
};

/// What an entry maps a key to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryTarget {
    /// A redirect to this path.
    Redirect(String),
    /// A provider, or `None` when it is not one that the program names: it holds a parameter of the
    /// impl, or the entry has nothing for the key.
    Provider(Option<String>),
}

/// What the entry `side` maps `key` to. An entry for every key maps each to another type, and any
/// other entry has one type, whatever `key` is.
#[cgp_fn(CanReadEntryTarget)]
#[uses(
    CanRecognizeParam,
    CanReadJoinedDelegate,
    CanReadDelegate,
    CanReadRedirect,
    CanPrintTy
)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasConflictSideType.{open ConflictSide})]
pub fn entry_target(&self, side: &ConflictSide, key: Ty) -> EntryTarget {
    let delegate = if self.is_type_param(side.key) {
        self.joined_delegate(side.impl_did, side.key, key)
    } else {
        self.delegate_of(side.impl_did)
    };
    let Some(delegate) = delegate else {
        return EntryTarget::Provider(None);
    };
    match self.redirect_path(delegate) {
        Some(path) => EntryTarget::Redirect(path),
        None => {
            EntryTarget::Provider((!self.holds_param(delegate)).then(|| self.print_ty(delegate)))
        }
    }
}

/// The conflict of two entries for one key of which one or both redirect it, on `subject`, the
/// table or the namespace that they are in. `None` when neither redirects, when their keys differ,
/// or when the key has no wording.
///
/// Two entries are for one key when their keys read alike, or when one of them covers every key.
///
/// Postcondition: the conflict names the key as the entry that writes one does, and the later of
/// two that do. Two redirects are named in the order of the entries. A single one gives the other
/// entry's provider and the type parameters of the component, which the redirect appends to the
/// path.
#[cgp_fn(CanRelateRedirects)]
#[uses(
    CanReadEntryTarget,
    CanRecognizeParam,
    CanDescribeKey,
    CanReadComponentParams
)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasConflictSideType.{open ConflictSide})]
pub fn relate_redirects(
    &self,
    subject: &str,
    first: &ConflictSide,
    conflicting: &ConflictSide,
) -> Option<WiringConflict> {
    let key_of = |side: &ConflictSide| self.describe_key(side.key, side.impl_did);
    let conflicting_is_blanket = self.is_type_param(conflicting.key);
    let maps_one_key = conflicting_is_blanket
        || self.is_type_param(first.key)
        || key_of(first) == key_of(conflicting);
    if !maps_one_key {
        return None;
    }

    let named = if conflicting_is_blanket {
        first
    } else {
        conflicting
    };
    let context = subject.to_owned();
    match (
        self.entry_target(first, conflicting.key),
        self.entry_target(conflicting, first.key),
    ) {
        (EntryTarget::Redirect(first_path), EntryTarget::Redirect(second_path)) => {
            Some(WiringConflict::DuplicateRedirect(DuplicateRedirect {
                context,
                key: key_of(named)?,
                first_path,
                second_path,
            }))
        }
        (EntryTarget::Redirect(path), EntryTarget::Provider(provider))
        | (EntryTarget::Provider(provider), EntryTarget::Redirect(path)) => {
            Some(WiringConflict::RedirectCollision(RedirectCollision {
                context,
                key: key_of(named)?,
                path,
                provider,
                params: self.component_params(named.key),
            }))
        }
        (EntryTarget::Provider(_), EntryTarget::Provider(_)) => None,
    }
}

/// The conflict of two entries on `subject` that wire their keys themselves, where `first_key` and
/// `key` describe the keys of `first` and `conflicting`. `None` when the key that they share has no
/// wording.
///
/// Postcondition: keys that read alike are one key wired twice. Otherwise one key is said to cover
/// another, and it does match every key that the other matches: the later entry's covers the
/// earlier one's, as `@C.<T> Wrap<T>` after `@C.Wrap<u64>` does, or else the earlier entry's covers
/// what the two share. That is the later key whole when the earlier one covers it, and the part in
/// common when neither covers the other, as `@C.Eval.u64` is for `@C.Eval` and `@C.<Code>
/// Code.u64`.
#[cgp_fn(CanRelateDirectEntries)]
#[uses(CanCompareKeys, CanDescribeKey)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasConflictSideType.{open ConflictSide})]
pub fn relate_direct_entries(
    &self,
    subject: String,
    first: &ConflictSide,
    first_key: WiringKey,
    conflicting: &ConflictSide,
    key: WiringKey,
) -> Option<WiringConflict> {
    if first_key == key {
        return Some(WiringConflict::DuplicateWiring(DuplicateWiring {
            context: subject,
            key,
        }));
    }
    let (covered, covering) = if self.covers_key(conflicting, first) {
        (first_key, key)
    } else {
        let shared = self.shared_key(first, conflicting)?;
        (self.describe_key(shared, conflicting.impl_did)?, first_key)
    };
    Some(WiringConflict::OverlappingWiring(OverlappingWiring {
        context: subject,
        conflicting: covered,
        first: covering,
    }))
}
