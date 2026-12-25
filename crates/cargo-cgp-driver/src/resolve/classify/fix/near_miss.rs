//! Finding a near miss for a missing field or variant: a similar name the program wrote.

use cargo_cgp_facts::{HasTyType, SimilarFieldFinder, SimilarFieldFinderComponent};
use cargo_cgp_fields::{TupleIndexNamer, TupleIndexNamerComponent};
use cargo_cgp_item_names::INDEX_TYPE;
use cargo_cgp_similar::similar_name;
use cgp::prelude::*;
use rustc_hir::def::CtorKind;
use rustc_middle::ty::{self, Ty};

use crate::resolve::classify::has_named_fields;

/// A named field of `owner`'s struct whose name is a likely slip of the missing `field`, such as
/// `first_name` for `frist_name`. `None` when `owner` is not a struct or carries no such field.
pub fn similar_field(owner: Ty<'_>, field: &str) -> Option<String> {
    let ty::Adt(def, _) = owner.kind() else {
        return None;
    };
    if !has_named_fields(owner) {
        return None;
    }
    let names: Vec<String> = def
        .non_enum_variant()
        .fields
        .iter()
        .map(|field| field.name.to_string())
        .collect();
    similar_name(field, names.iter().map(String::as_str)).map(str::to_owned)
}

/// Compares the name with those that the struct declares, as [`similar_field`] does.
#[cgp_impl(new CompareDeclaredNames)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> SimilarFieldFinder {
    fn similar_field(&self, owner: Ty, name: &str) -> Option<String> {
        similar_field(owner, name)
    }
}

/// The `Index<N>` tag of the tuple-struct field of `owner` whose position `field` spells, such as
/// `Index<0>` for `0`: a tuple field is keyed by its `Index`, never by a `Symbol!` of its digits.
/// `None` when `owner` is not a tuple struct, or `field` is not one of its positions.
pub fn tuple_index_tag(owner: Ty<'_>, field: &str) -> Option<String> {
    let ty::Adt(def, _) = owner.kind() else {
        return None;
    };
    let variant = def.non_enum_variant();
    if !def.is_struct() || variant.ctor_kind() != Some(CtorKind::Fn) {
        return None;
    }
    let position: usize = field.parse().ok()?;
    (position < variant.fields.len() && position.to_string() == field)
        .then(|| format!("{INDEX_TYPE}<{position}>"))
}

/// Reads the position off the struct's constructor, as [`tuple_index_tag`] does.
///
/// An enum makes the reader panic, where the question has the answer `None`. The emitter of the
/// tool contains the panic, so a field that an enum lacks keeps rustc's own error.
#[cgp_impl(new ReadTuplePosition)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TupleIndexNamer {
    fn tuple_index_tag(&self, ty: Ty, name: &str) -> Option<String> {
        tuple_index_tag(ty, name)
    }
}

/// A variant of `owner`'s enum whose name is a likely slip of the missing `variant`, such as
/// `Circle` for `circle`. `None` when `owner` is not an enum or carries no such variant.
pub fn similar_variant(owner: Ty<'_>, variant: &str) -> Option<String> {
    let ty::Adt(def, _) = owner.kind() else {
        return None;
    };
    if !def.is_enum() {
        return None;
    }
    let names: Vec<String> = def
        .variants()
        .iter()
        .map(|variant| variant.name.to_string())
        .collect();
    similar_name(variant, names.iter().map(String::as_str)).map(str::to_owned)
}
