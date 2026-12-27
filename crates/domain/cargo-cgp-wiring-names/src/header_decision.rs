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

use cargo_cgp_facts::{CanFindImportPath, CanNameItem, HasDefIdType, HasSpanType};
use cargo_cgp_item_names::COMPONENT_MARKER_SUFFIX;
use cargo_cgp_stage::{HasReshapeType, Suggestion};
use cgp::prelude::*;

use crate::{
    CanCountImportPaths, CanFindHidingCrate, CanFindProviderHeader, CanListParamNames,
    CanPrintRequirement, CanReadAttribute, CanReadMarkedKey, CanReadScope, ComponentNotImported,
    ComponentNotInModule, ComponentPrivate, DerivedComponentName, HasProviderHeaderType,
    ImportEdit, NameFix, ProviderHeader, UnresolvedWiringName, attribute_naming,
    derived_component_name_fix_message, is_missing_generics_text, is_unmarked_provider_text,
};

/// The component that a header derives from the trait's name `written`.
pub fn derived_component(written: &str) -> String {
    format!("{written}{COMPONENT_MARKER_SUFFIX}")
}

/// The mistake behind a component that `header` derives and that names nothing. `name`, from
/// rustc's message, has to be the derived name, and `module` is the module that rustc says lacks
/// it, when the header names the trait by a path.
///
/// Postcondition: a component that its crate does not export is private, whatever name the header
/// derives. One of the derived name, without parameters, is not imported, or not re-exported by
/// `module`. Any other component means that the header derives the wrong name. `None` when an
/// exported component has no import path, which leaves the diagnostic as rustc wrote it.
#[cgp_fn]
#[uses(
    CanNameItem,
    CanListParamNames,
    CanFindImportPath,
    PrivateComponent,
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
    if let Some(private) = self.private_component(header.marker, header.provider_trait) {
        return Some(UnresolvedWiringName::ComponentPrivate(private));
    }
    if self.item_name(header.marker) != name || !self.param_names(header.marker).is_empty() {
        return self
            .word_derived_component_name(header, false)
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

/// The component of the key `marker` as one that its crate does not export, or `None` when it does.
///
/// Precondition: the program can name `trait_did`, the component's provider trait or consumer
/// trait.
#[cgp_fn]
#[uses(CanFindHidingCrate, CanNameItem)]
#[use_type(HasDefIdType.DefId)]
pub fn private_component(&self, marker: DefId, trait_did: DefId) -> Option<ComponentPrivate> {
    let crate_name = self.hiding_crate(marker)?;
    Some(ComponentPrivate {
        component: self.item_name(marker),
        crate_name,
        exported_trait: self.item_name(trait_did),
    })
}

/// The mistake of `header`, which derives a name that is not its component's: the trait is imported
/// under another name, the component's `name:` renames its key or gives it parameters, or another
/// struct has the derived name where the header is. `is_name_taken` says that this struct has the
/// name of the key too. `None` when the header's source is not at hand, or no attribute opens
/// before the provider that one has to hold.
///
/// Postcondition: a key whose name is taken is given by a path, so that the two components read
/// apart. Without a path to import it by, that is the one of its definition, which no attribute of
/// the program can name.
#[cgp_fn]
#[uses(
    CanNameItem,
    CanListParamNames,
    CanFindImportPath,
    CanPrintRequirement,
    CanReadScope,
    CanReadAttribute,
    HeaderArgs
)]
#[use_type(HasProviderHeaderType.{open ProviderHeader})]
pub fn word_derived_component_name(
    &self,
    header: &ProviderHeader,
    is_name_taken: bool,
) -> Option<DerivedComponentName> {
    let marker = self.item_name(header.marker);
    let path = self.import_path(header.marker);
    let component = if is_name_taken {
        path.clone()
            .unwrap_or_else(|| self.print_item(header.marker))
    } else {
        marker.clone()
    };
    // The attribute has to resolve where the header is, so a key that is not in scope there goes
    // by its path. A name that is taken there would stand for the other struct.
    let key = if self.is_in_scope(header.marker, header.impl_did) {
        Some(marker)
    } else {
        path.or_else(|| (!is_name_taken).then_some(marker))
    };
    let (args, _) = self.header_args(header);
    let source = self.attribute_source(header.impl_did)?;
    let attribute = match key {
        Some(key) => Some(attribute_naming(&source, &with_args(&key, &args))?.text),
        None => None,
    };
    Some(DerivedComponentName {
        derived: derived_component(&header.written),
        written: header.written.clone(),
        provider_trait: self.item_name(header.provider_trait),
        component: with_args(&component, &self.param_names(header.marker)),
        attribute,
        imports_component: self.is_imported_by_name(header.marker, header.impl_did),
    })
}

/// The fix of `header`, which derives a name that is not its component's, at `name_span`: the
/// component added to the header's attribute. A key that is not in scope at the header is imported
/// by the same fix, or written by its path when the module has no place for a `use` line, or when
/// `is_name_taken` says that it has another struct of the key's name.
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
    is_name_taken: bool,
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
    let import = if is_name_taken {
        None
    } else {
        self.import_edit(header.impl_did, &path)
    };
    match import {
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

/// Whether the name that `header` derives is another struct than its component's key. The macro
/// then marks the provider for that struct.
///
/// Postcondition: `false` for a header whose attribute names a key, unless that key has the derived
/// name too.
#[cgp_fn]
#[uses(CanReadMarkedKey, CanNameItem)]
#[use_type(HasProviderHeaderType.{open ProviderHeader})]
pub fn derives_another_struct(&self, header: &ProviderHeader) -> bool {
    self.marked_key(header.impl_did).is_some_and(|key| {
        key != header.marker && self.item_name(key) == derived_component(&header.written)
    })
}

/// The mistake that an error with the text `message` at `caret` is about, with its fix, when a
/// provider header derives a name that resolves and is not what its component's key needs. The
/// definition is the impl of the header, by which two errors on one header are told to be one
/// mistake.
///
/// Postcondition: the error is one of these, and `None` stands for any other:
///
/// - An `E0107` on the trait's name in the header, which says that the derived struct lacks its
///   arguments. The struct is the component's key, whose parameters the header left out, or another
///   one. The message has to name it, since a wrong number of the trait's own arguments is reported
///   at the same name.
/// - An `E0277` on the provider, which says that it is not marked for the component's key. The
///   derived struct is then another one.
#[cgp_fn]
#[uses(
    CanFindProviderHeader,
    CanNameItem,
    CanListParamNames,
    DerivesAnotherStruct,
    ReportDerivedName
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasProviderHeaderType.{open ProviderHeader},
)]
pub fn classify_derived_component_name(
    &self,
    caret: Span,
    message: &str,
) -> Option<(DefId, UnresolvedWiringName, Option<Suggestion>)> {
    let is_unmarked = is_unmarked_provider_text(message);
    let header: ProviderHeader = if is_unmarked {
        self.header_of_provider_at(caret)?
    } else {
        self.provider_header_at(caret)?
    };
    let derived = derived_component(&header.written);
    if !is_unmarked && !is_missing_generics_text(message, &derived) {
        return None;
    }
    let has_derived_name = self.item_name(header.marker) == derived;
    let is_another = self.derives_another_struct(&header);
    let lacks_params = has_derived_name && !self.param_names(header.marker).is_empty();
    if !is_another && (is_unmarked || !lacks_params) {
        return None;
    }
    self.report_derived_name(&header, caret, is_another && has_derived_name)
}

/// The mistake that an `E0726` at `path` is about, with its fix, when a provider header derives a
/// name that resolves to a struct with lifetimes. The definition is the impl of the header, as for
/// [`ClassifyDerivedComponentName`].
///
/// The compiler reports a path that leaves out its lifetimes at the whole path. The macro gives the
/// derived key the path of the header's trait, without arguments. The trait always has the context
/// as an argument, so an error on a lifetime of the trait itself is at a longer place.
///
/// Postcondition: the struct that the macro marked the provider for has the derived name and takes
/// a lifetime. It is the component's key or another struct. `None` for any other error.
#[cgp_fn]
#[uses(
    CanFindProviderHeader,
    CanReadMarkedKey,
    CanNameItem,
    CanListParamNames,
    ReportDerivedName
)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasProviderHeaderType.{open ProviderHeader},
)]
pub fn classify_key_without_lifetimes(
    &self,
    path: Span,
) -> Option<(DefId, UnresolvedWiringName, Option<Suggestion>)> {
    let header: ProviderHeader = self.header_of_path_at(path)?;
    let derived = derived_component(&header.written);
    let key = self.marked_key(header.impl_did)?;
    let takes_lifetime = |param: &String| param.starts_with('\'');
    if self.item_name(key) != derived || !self.param_names(key).iter().any(takes_lifetime) {
        return None;
    }
    let is_name_taken = key != header.marker && self.item_name(header.marker) == derived;
    self.report_derived_name(&header, path, is_name_taken)
}

/// The report on `header`, which derives a name that is not what its component's key needs, for an
/// error at `caret`: the impl of the header, the mistake, and its fix. `is_name_taken` says that
/// another struct has the key's name where the header is.
///
/// Postcondition: a component that its crate does not export is private, without a fix, whatever
/// the header derives and whatever else has that name. Any other one means that the header derives
/// the wrong name, and gives `None` when that mistake has no wording.
#[cgp_fn]
#[uses(PrivateComponent, WordDerivedComponentName, DerivedComponentFix)]
#[use_type(
    HasDefIdType.DefId,
    HasSpanType.Span,
    HasReshapeType.{open Suggestion},
    HasProviderHeaderType.{open ProviderHeader},
)]
pub fn report_derived_name(
    &self,
    header: &ProviderHeader,
    caret: Span,
    is_name_taken: bool,
) -> Option<(DefId, UnresolvedWiringName, Option<Suggestion>)> {
    if let Some(private) = self.private_component(header.marker, header.provider_trait) {
        let mistake = UnresolvedWiringName::ComponentPrivate(private);
        return Some((header.impl_did, mistake, None));
    }
    let name = self.word_derived_component_name(header, is_name_taken)?;
    let mistake = UnresolvedWiringName::DerivedComponentName(name);
    let fix = self.derived_component_fix(header, caret, is_name_taken);
    Some((header.impl_did, mistake, fix))
}

/// `name` with its arguments, `name<A, B>`, or `name` alone without any.
fn with_args(name: &str, args: &[String]) -> String {
    if args.is_empty() {
        name.to_owned()
    } else {
        format!("{name}<{}>", args.join(", "))
    }
}
