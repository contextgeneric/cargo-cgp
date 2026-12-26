//! Writing a trait with its arguments, as a bound does.

use rustc_middle::ty::TraitRef;
use rustc_middle::ty::print::{PrintTraitRefExt as _, with_forced_trimmed_paths};

/// The trait of `trait_ref` with its arguments, without the type that it is for:
/// `CanFormatPair<(u32, u64)>`. The trait has the name `name` where one is given.
///
/// Every other name is without its path. A definition of another crate has the name on the shortest
/// public path to it. Arguments at the end are left out where they equal the defaults of their
/// parameters.
pub fn trait_path_named(trait_ref: TraitRef<'_>, name: Option<&str>) -> String {
    let printed = with_forced_trimmed_paths!(trait_ref.print_only_trait_path().to_string());
    let Some(name) = name else {
        return printed;
    };
    let arguments = printed.find('<').map_or("", |start| &printed[start..]);
    format!("{name}{arguments}")
}
