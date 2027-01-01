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

/// What a statement in the wiring of a table can use to write a short name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortNameFacts {
    /// The short name's own name.
    pub own_name: String,
    /// The names that stand for it where the statement is, apart from the parameters of the table.
    pub names_in_scope: Vec<String>,
    /// The names of the table's parameters, each of which hides an item of its name.
    pub table_params: Vec<String>,
    /// The path by which the module of the statement can import it.
    pub path: Option<String>,
    /// Whether its own name stands for anything in that module.
    pub is_name_taken: bool,
}

/// How a statement can write the short name that `facts` are about.
///
/// Postcondition: the place is the first name in scope that no parameter of the table hides.
/// Without such a name, it is the path. The path is imported, unless the own name is taken or
/// hidden by a parameter: the statement then writes the whole path. Without a path too, the short
/// name is out of reach.
pub fn place_short_name(facts: ShortNameFacts) -> ShortNamePlace {
    let ShortNameFacts {
        own_name,
        names_in_scope,
        table_params,
        path,
        is_name_taken,
    } = facts;
    let mut names = names_in_scope.into_iter();
    if let Some(name) = names.find(|name| !table_params.contains(name)) {
        return ShortNamePlace::InScope(name);
    }
    match path {
        None => ShortNamePlace::OutOfReach,
        Some(path) if is_name_taken || table_params.contains(&own_name) => {
            ShortNamePlace::ByPath(path)
        }
        Some(path) => ShortNamePlace::Import {
            name: own_name,
            path,
        },
    }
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
