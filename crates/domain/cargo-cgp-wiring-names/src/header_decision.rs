//! Deciding what is wrong with the component that a `#[cgp_impl]` or `#[cgp_provider]` header
//! derives, when it does not resolve.
//!
//! The macros derive a provider's component from its provider trait's path as written, appending
//! `Component` to the last segment and spanning the key on that segment's name, so a key that does
//! not resolve is reported on the trait's name in the header. The header's own trait reference
//! resolves, so the provider trait, and through its delegation blanket the real component, is read
//! by its definition, never by name.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{CanFindImportPath, CanNameItem, HasSpanType};
use cargo_cgp_item_names::COMPONENT_MARKER_SUFFIX;
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    CanCountImportPaths, CanFindProviderHeader, CanListParamNames, CanReadAttribute, CanReadScope,
    ComponentNotImported, ComponentNotInModule, DerivedComponentName, HasProviderHeaderType,
    ImportEdit, NameFix, ProviderHeader, UnresolvedWiringName, attribute_naming,
    derived_component_name_fix_message, is_missing_generics_text,
};

/// The component that a header derives from the trait's name `written`.
pub fn derived_component(written: &str) -> String {
    format!("{written}{COMPONENT_MARKER_SUFFIX}")
}

/// The mistake behind a component that `header` derives and that names nothing. `name`, from
/// rustc's message, has to be the derived name, and `module` is the module that rustc says lacks
/// it, when the header names the trait by a path.
///
/// Postcondition: a component of the derived name, without parameters, is not imported, or not
/// re-exported by `module`. Any other component means that the header derives the wrong name.
/// `None` when the component has no import path, which leaves the diagnostic as rustc wrote it.
#[cgp_fn]
#[uses(
    CanNameItem,
    CanListParamNames,
    CanFindImportPath,
    WordDerivedComponentName
)]
#[use_type(HasProviderHeaderType.{open ProviderHeader})]
pub fn header_component_mistake(
    &self,
    header: &ProviderHeader,
    name: &str,
    module: Option<&str>,
) -> Option<UnresolvedWiringName> {
    if name != derived_component(&header.written) {
        return None;
    }
    if self.item_name(header.marker) != name || !self.param_names(header.marker).is_empty() {
        return self
            .word_derived_component_name(header)
            .map(UnresolvedWiringName::DerivedComponentName);
    }
    let path = self.import_path(header.marker)?;
    let component = name.to_owned();
    Some(match module {
        None => {
            UnresolvedWiringName::ComponentNotImported(ComponentNotImported { component, path })
        }
        Some(module) => {
            let (defining_module, _) = path.rsplit_once("::")?;
            let provider_trait = self.item_name(header.provider_trait);
            UnresolvedWiringName::ComponentNotInModule(ComponentNotInModule {
                component,
                module: module.to_owned(),
                trait_path: format!("{defining_module}::{provider_trait}"),
            })
        }
    })
}

/// The mistake of `header`, which derives a name that is not its component's: the trait is imported
/// under another name, or the component's `name:` renames its key or gives it parameters. `None`
/// when the header's source is not at hand, or no attribute opens before the provider that one has
/// to hold.
#[cgp_fn]
#[uses(
    CanNameItem,
    CanListParamNames,
    CanFindImportPath,
    CanReadScope,
    CanReadAttribute,
    HeaderArgs
)]
#[use_type(HasProviderHeaderType.{open ProviderHeader})]
pub fn word_derived_component_name(&self, header: &ProviderHeader) -> Option<DerivedComponentName> {
    let marker = self.item_name(header.marker);
    let (args, _) = self.header_args(header);
    // The attribute has to resolve where the header is, so a key that is not in scope there goes
    // by its path.
    let key = if self.is_in_scope(header.marker, header.impl_did) {
        marker.clone()
    } else {
        self.import_path(header.marker)
            .unwrap_or_else(|| marker.clone())
    };
    let source = self.attribute_source(header.impl_did)?;
    Some(DerivedComponentName {
        derived: derived_component(&header.written),
        written: header.written.clone(),
        provider_trait: self.item_name(header.provider_trait),
        component: with_args(&marker, &self.param_names(header.marker)),
        attribute: attribute_naming(&source, &with_args(&key, &args))?.text,
        imports_component: self.is_imported_by_name(header.marker, header.impl_did),
    })
}

/// The fix of `header`, which derives a name that is not its component's, at `name_span`: the
/// component added to the header's attribute. A key that is not in scope at the header is imported
/// by the same fix, or written by its path when the module has no place for a `use` line.
///
/// Postcondition: the fix is machine-applicable when the header writes an argument for each of the
/// key's parameters, and one path alone imports a key that the fix imports. `None` when the
/// attribute is not found, when the program cannot edit it or the name, and when a key that is not
/// in scope has no import path.
#[cgp_fn]
#[uses(
    CanNameItem,
    CanFindImportPath,
    CanCountImportPaths,
    CanReadScope,
    CanReadAttribute,
    HeaderArgs,
    ImportEdit,
    NameFix
)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion}, HasProviderHeaderType.{open ProviderHeader})]
pub fn derived_component_fix(
    &self,
    header: &ProviderHeader,
    name_span: Span,
) -> Option<Suggestion> {
    let (args, all_written) = self.header_args(header);
    let naming_edit = |key: &str| {
        let source = self.attribute_source(header.impl_did)?;
        let (place, text) = attribute_naming(&source, &with_args(key, &args))?.insertion?;
        Some((self.attribute_place(header.impl_did, place)?, text))
    };
    let marker = self.item_name(header.marker);
    if self.is_in_scope(header.marker, header.impl_did) {
        let message = derived_component_name_fix_message(false);
        return self.name_fix(message, vec![naming_edit(&marker)?], name_span, all_written);
    }
    let path = self.import_path(header.marker)?;
    match self.import_edit(header.impl_did, &path) {
        Some(import) => {
            let one_path = self.has_one_import_path(header.marker, header.impl_did);
            let edits = vec![import, naming_edit(&marker)?];
            let message = derived_component_name_fix_message(true);
            self.name_fix(message, edits, name_span, all_written && one_path)
        }
        None => {
            let message = derived_component_name_fix_message(false);
            self.name_fix(message, vec![naming_edit(&path)?], name_span, all_written)
        }
    }
}

/// The arguments that the attribute of `header` gives its component's key, and whether the header
/// writes each of them.
///
/// A key takes its parameters from the provider trait by name, so each argument is the one that the
/// header writes at that parameter's place. A parameter without one keeps its name, as when the
/// header leaves a lifetime out, or the trait has no parameter of the name.
#[cgp_fn]
#[uses(CanListParamNames)]
#[use_type(HasProviderHeaderType.{open ProviderHeader})]
pub fn header_args(&self, header: &ProviderHeader) -> (Vec<String>, bool) {
    let trait_params = self.param_names(header.provider_trait);
    let arg_for = |param: &String| {
        if header.args.len() != trait_params.len() {
            return None;
        }
        let place = trait_params.iter().position(|known| known == param)?;
        header.args[place].clone()
    };
    let mut all_written = true;
    let args = self.param_names(header.marker).into_iter().map(|param| {
        arg_for(&param).unwrap_or_else(|| {
            all_written = false;
            param
        })
    });
    let args = args.collect();
    (args, all_written)
}

/// The mistake that an `E0107` with the text `message` at `caret` is about, with its fix, when a
/// provider header there derives its component's key without the parameters that the key takes.
///
/// The message has to name the derived key, since a wrong number of the trait's own arguments is
/// reported at the same name.
#[cgp_fn]
#[uses(
    CanFindProviderHeader,
    CanNameItem,
    CanListParamNames,
    WordDerivedComponentName,
    DerivedComponentFix
)]
#[use_type(HasSpanType.Span, HasReshapeType.{open Suggestion}, HasProviderHeaderType.{open ProviderHeader})]
pub fn classify_derived_component_without_args(
    &self,
    caret: Span,
    message: &str,
) -> Option<(DerivedComponentName, Option<Suggestion>)> {
    let header: ProviderHeader = self.provider_header_at(caret)?;
    let derived = derived_component(&header.written);
    if !is_missing_generics_text(message, &derived)
        || self.item_name(header.marker) != derived
        || self.param_names(header.marker).is_empty()
    {
        return None;
    }
    let mistake = self.word_derived_component_name(&header)?;
    Some((mistake, self.derived_component_fix(&header, caret)))
}

/// `name` with its arguments, `name<A, B>`, or `name` alone without any.
fn with_args(name: &str, args: &[String]) -> String {
    if args.is_empty() {
        name.to_owned()
    } else {
        format!("{name}<{}>", args.join(", "))
    }
}
