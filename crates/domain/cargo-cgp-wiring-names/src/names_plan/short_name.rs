//! Planning the error on the name of an abstract type in a `type` statement.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{CanFindImportPath, CanNameItem, HasDefIdType, HasSpanType};
use cargo_cgp_similar::similar_name;
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    CanFindOtherEntry, CanListShortNames, CanReadScope, HasNamesPlanType, HasNamesPlannerType,
    HasShortNameType, ImportFix, MisspelledTypeName, NameAction, NamesPlanner, OtherEntry,
    SHORT_NAME_IMPORT_FIX_MESSAGE, SIMILAR_TYPE_MESSAGE, ShortName, SimilarNameFix,
    TypeNotImported, UnresolvedWiringName,
};

/// The short names that the name `name` in the `type` statement `impl_did` can mean: those called
/// `name`, or else those with the closest name. They share one name, and are empty when none is
/// close.
///
/// Only a short name that the statement's module has in scope or can import counts. A type of the
/// program does not, whatever its name, since a statement binds a key alone.
#[cgp_fn]
#[uses(CanListShortNames, CanNameItem, CanReadScope, CanFindImportPath)]
#[use_type(
    HasDefIdType.DefId,
    HasShortNameType.{open ShortName},
    HasNamesPlannerType.{open NamesPlanner},
)]
pub fn short_names_meant(
    &self,
    planner: &mut NamesPlanner,
    name: &str,
    impl_did: DefId,
) -> Vec<ShortName> {
    let known = planner
        .short_names
        .get_or_insert_with(|| self.short_names());
    let mut reachable = known.clone();
    reachable.retain(|short_name| {
        self.is_in_scope(short_name.alias, impl_did)
            || self.import_path(short_name.alias, Some(impl_did)).is_some()
    });
    let names: Vec<String> = reachable
        .iter()
        .map(|short_name| self.item_name(short_name.alias))
        .collect();
    let meant = if names.iter().any(|known| known == name) {
        Some(name)
    } else {
        similar_name(name, names.iter().map(String::as_str))
    };
    reachable.retain(|short_name| Some(&*self.item_name(short_name.alias)) == meant);
    reachable
}

/// The action for a name that is the key of the `type` statement `impl_did`, at `span`. The one
/// [short name](ShortNamesMeant::short_names_meant) called `name` needs an import. One with a
/// similar name is named, as an edit where it is in scope and no other entry of the same type has
/// its key. `None` when no short name is meant, and when several are called `name`: `rustc`'s error
/// then stays, which lists an import for each.
#[cgp_fn]
#[uses(
    ShortNamesMeant,
    CanNameItem,
    CanReadScope,
    CanFindOtherEntry,
    CanFindImportPath,
    ImportFix,
    SimilarNameFix
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasShortNameType.{open ShortName},
    HasNamesPlannerType.{open NamesPlanner},
    HasNamesPlanType.{open NameAction},
)]
pub fn plan_short_name(
    &self,
    planner: &mut NamesPlanner,
    name: &str,
    impl_did: DefId,
    span: Span,
) -> Option<NameAction> {
    let meant = self.short_names_meant(planner, name, impl_did);
    let similar = self.item_name(meant.first()?.alias);
    if similar == name {
        let [short_name] = &meant[..] else {
            return None;
        };
        let path = self.import_path(short_name.alias, Some(impl_did))?;
        let message = SHORT_NAME_IMPORT_FIX_MESSAGE;
        let fix: Option<Suggestion> =
            self.import_fix(impl_did, short_name.alias, &path, message, span);
        let mistake = UnresolvedWiringName::TypeNotImported(TypeNotImported {
            name: name.to_owned(),
            path,
        });
        return Some(Self::new_name_action(mistake, fix));
    }
    // Beside an entry that has the key already, the edit would bind the type twice.
    let can_bind = |short_name: &ShortName| {
        self.is_in_scope(short_name.alias, impl_did)
            && self.other_entry(impl_did, short_name.marker) != OtherEntry::ForSame
    };
    let fix: Option<Suggestion> = meant
        .iter()
        .any(can_bind)
        .then(|| self.similar_name_fix(SIMILAR_TYPE_MESSAGE, &similar, span))
        .flatten();
    let mistake = UnresolvedWiringName::MisspelledTypeName(MisspelledTypeName {
        name: name.to_owned(),
        similar,
    });
    Some(Self::new_name_action(mistake, fix))
}
