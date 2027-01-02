//! Finding a near miss for a missing variant: a similar name that the program wrote.

use cargo_cgp_similar::similar_name;
use rustc_middle::ty::{self, Ty};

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
