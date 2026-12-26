//! Deciding which associated type a `#[use_type]` import misspells.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_facts::{CanReadSourceText, HasDefIdType, HasSpanType};
use cargo_cgp_similar::similar_name;
use cgp::prelude::*;

use crate::{
    CanListAssociatedTypes, CanReadPathTrait, CanReadPrecedingText, EnclosingDefinition,
    UseTypeMisspelling,
};

/// The import behind the missing type `type_name` of the trait that the program knows as
/// `trait_name`, which the definition at `caret` names, with the type that it means.
///
/// `None` when the program qualified the name there itself, as `<Self as Trait>::Name`, since that
/// path is respelled where it stands, also inside a macro of the program's own. No `#[use_type]`
/// before the place then [names the type](imports_type). `None` as well when nothing says which
/// type the import means.
#[cgp_fn]
#[uses(
    CanReadPrecedingText,
    CanReadSourceText,
    CanReadPathTrait,
    EnclosingDefinition,
    MeantAssociatedType
)]
#[use_type(HasSpanType.Span)]
pub fn classify_use_type_misspelling(
    &self,
    caret: Span,
    type_name: &str,
    trait_name: &str,
) -> Option<UseTypeMisspelling> {
    let before = self.text_before(caret)?;
    if before.trim_end().ends_with("::") || !imports_type(&before, type_name) {
        return None;
    }
    let alias = self.source_text(caret)?;
    self.enclosing_definition(caret)?;
    let similar = self.meant_associated_type(type_name, self.trait_of_path(caret)?)?;
    Some(UseTypeMisspelling {
        type_name: type_name.to_owned(),
        trait_name: trait_name.to_owned(),
        similar,
        alias_is_name: alias == type_name,
    })
}

/// Whether a `#[use_type(…)]` in the source `text` has the name `type_name` among its arguments.
pub fn imports_type(text: &str, type_name: &str) -> bool {
    text.split("#[use_type(").skip(1).any(|rest| {
        let arguments = rest.split(")]").next().unwrap_or_default();
        let mut names = arguments.split(|part: char| !part.is_alphanumeric() && part != '_');
        names.any(|name| name == type_name)
    })
}

/// The associated type that an import of `type_name` from the trait `trait_did` means: the only one
/// of the trait, whatever its name, or else the one that `type_name` is a slip of.
#[cgp_fn]
#[uses(CanListAssociatedTypes)]
#[use_type(HasDefIdType.DefId)]
pub fn meant_associated_type(&self, type_name: &str, trait_did: DefId) -> Option<String> {
    let types = self.associated_types(trait_did);
    match types.as_slice() {
        [only] => Some(only.clone()),
        _ => similar_name(type_name, types.iter().map(String::as_str)).map(str::to_owned),
    }
}
