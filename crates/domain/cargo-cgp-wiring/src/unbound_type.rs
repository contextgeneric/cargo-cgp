//! Naming the abstract type whose key a table has no entry for, and the statement that binds it.

use cargo_cgp_facts::{
    BoundType, CanDecodeSymbol, CanFindBoundType, CanNameItem, CanNameTrait, CanPrintTy,
    CanSplitPath, HasBoundTypeType, HasDefIdType, HasTyType,
};
use cargo_cgp_phrase::with_arguments;
use cgp::prelude::*;

use crate::{CanListPathSegments, CanRenderPath, TypeStatement, UnboundType};

/// How the wiring of a table can write the short name of a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortNamePlace {
    /// In scope, under this name.
    InScope(String),
    /// Not in scope. The path imports it under its own name.
    Import {
        /// Its own name.
        name: String,
        /// The path.
        path: String,
    },
    /// Its own name stands for another item or for a type parameter there, so the statement has to
    /// write this path.
    ByPath(String),
    /// No path leads to it from there.
    OutOfReach,
}

/// Finding how the wiring of a table can write the short name of a key.
#[cgp_component(ShortNamePlacer)]
#[prefix(@cargo_cgp.wiring in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanPlaceShortName {
    /// How a `type` statement in the wiring of `table` can write `short_name`, the alias of an
    /// abstract type's key.
    ///
    /// The statement is taken to stand where this crate's first entry of `table` does, or beside
    /// the type of `table` when this crate has no entry of it. A table without either, such as a
    /// context of another crate, can have no statement, so the answer is `OutOfReach`.
    fn short_name_place(&self, short_name: DefId, table: Ty) -> ShortNamePlace;
}

/// The abstract type that `key` binds, or `None` when `key` binds none, or when its key has no
/// short name, as with `cgp` 0.8.0. `key` is what an entry maps: a component's key, or a path that
/// leads to one.
///
/// Postcondition: the type has the arguments of its key. The trait has those that the path gives
/// after the key, and none when `key` is no path, since a plain key serves all of them.
#[cgp_fn(CanNameUnboundType)]
#[uses(
    CanFindBoundType,
    CanNameItem,
    CanNameTrait,
    CanPrintTy,
    CanFindKeyInPath,
    CanListPathSegments
)]
#[use_type(HasTyType.Ty, HasBoundTypeType.{open BoundType})]
pub fn unbound_type(&self, key: Ty) -> Option<UnboundType> {
    let (component, params) = match self.key_in_path(key) {
        Some((component, _, rest)) => (component, self.path_segments(rest)),
        None => (key, Vec::new()),
    };
    let bound: BoundType = self.bound_type(component)?;
    bound.short_name?;
    let printed = self.print_ty(component);
    let params: Vec<String> = params
        .into_iter()
        .map(|param| self.print_ty(param))
        .collect();
    Some(UnboundType {
        name: format!("{}{}", self.item_name(bound.assoc), arguments_of(&printed)),
        trait_name: with_arguments(&self.trait_name(bound.consumer), &params),
    })
}

/// The statement that binds, in the wiring of `table`, the abstract type that `key` does: the key
/// of an entry, as [`CanNameUnboundType`] takes it. `None` when `key` binds none, when its key has
/// no short name that the wiring can write, and when a segment of the path has no spelling.
#[cgp_fn(CanWriteTypeStatement)]
#[uses(
    CanFindBoundType,
    CanPrintTy,
    CanFindKeyInPath,
    CanRenderPath,
    CanPlaceShortName
)]
#[use_type(HasTyType.Ty, HasBoundTypeType.{open BoundType})]
pub fn type_statement(&self, table: Ty, key: Ty) -> Option<TypeStatement> {
    let (component, around) = match self.key_in_path(key) {
        Some((component, from_key, rest)) => {
            let whole = self.render_path(key)?;
            let before = whole.strip_suffix(self.render_path(from_key)?.strip_prefix('@')?)?;
            let after = self.render_path(rest)?.strip_prefix('@')?.to_owned();
            (component, Some((before.to_owned(), after)))
        }
        None => (key, None),
    };
    let bound: BoundType = self.bound_type(component)?;
    let (name, import) = match self.short_name_place(bound.short_name?, table) {
        ShortNamePlace::InScope(name) => (name, None),
        ShortNamePlace::Import { name, path } => (name, Some(path)),
        ShortNamePlace::ByPath(path) => (path, None),
        ShortNamePlace::OutOfReach => return None,
    };
    let short_key = format!("{name}{}", arguments_of(&self.print_ty(component)));
    let key = match around {
        None => short_key,
        Some((before, after)) if after.is_empty() => format!("{before}{short_key}"),
        Some((before, after)) => format!("{before}{short_key}.{after}"),
    };
    Some(TypeStatement { key, import })
}

/// The first segment of `path` that is no name, with the path that starts at it and the one that
/// follows it. `None` when `path` is no path or has names alone.
///
/// A `type` statement asks that segment for its key. So one that a type comes before, as in
/// `@MyApp.Error`, is not found, and no statement can bind it.
#[cgp_fn(CanFindKeyInPath)]
#[uses(CanSplitPath, CanDecodeSymbol)]
#[use_type(HasTyType.Ty)]
pub fn key_in_path(&self, path: Ty) -> Option<(Ty, Ty, Ty)> {
    let mut at = path;
    loop {
        let (segment, rest) = self.split_path(at)?;
        if self.decode_symbol(segment).is_none() {
            return Some((segment, at, rest));
        }
        at = rest;
    }
}

/// The arguments of a key that prints as `printed`, in their angle brackets, or nothing when it has
/// none.
fn arguments_of(printed: &str) -> &str {
    printed.find('<').map_or("", |at| &printed[at..])
}
