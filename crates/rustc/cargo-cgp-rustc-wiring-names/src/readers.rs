//! Reading from the compiler what the decisions on a wiring name ask.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_rustc_components::{
    is_consumer_trait, key_modules, marker_to_consumer, provider_blanket_marker,
};
use cargo_cgp_rustc_handle::{HasTcx, same_range};
use cargo_cgp_rustc_import_paths::{has_one_import_path, hiding_crate, public_dependency_path};
use cargo_cgp_rustc_wiring_entries::key_of_statement;
use cargo_cgp_wiring_names::{
    AttributeReader, AttributeReaderComponent, AttributeSource, Component, ComponentLister,
    ComponentListerComponent, EditablePlaceRecognizer, EditablePlaceRecognizerComponent,
    HasComponentType, HasNameSlotType, HasProviderHeaderType, HasShortNameType,
    HasStatementKeyType, HasUsePlaceType, HidingCrateFinder, HidingCrateFinderComponent,
    ImportPathCounter, ImportPathCounterComponent, KeyedConsumerFinder,
    KeyedConsumerFinderComponent, MarkedKeyReader, MarkedKeyReaderComponent, NameSlot,
    NameSlotLister, NameSlotListerComponent, NamedDefinitionFinder, NamedDefinitionFinderComponent,
    OtherEntry, OtherEntryFinder, OtherEntryFinderComponent, ParamNameLister,
    ParamNameListerComponent, ProviderHeader, ProviderHeaderFinder, ProviderHeaderFinderComponent,
    ProviderNameLister, ProviderNameListerComponent, RequirementPrinter,
    RequirementPrinterComponent, ScopeReader, ScopeReaderComponent, ShortName, ShortNameLister,
    ShortNameListerComponent, StatementKey, StatementKeyLister, StatementKeyListerComponent,
    StatementKeyRecognizer, StatementKeyRecognizerComponent, UsePlace, UsePlaceFinder,
    UsePlaceFinderComponent, WrittenKeyReader, WrittenKeyReaderComponent,
};
use cgp::prelude::*;
use rustc_hir::ItemKind;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{self, GenericParamDefKind, Ty};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::provider_header::{
    header_of_path_at, header_of_provider_at, marked_key, provider_header_at,
};
use crate::scope::module_imports;
use crate::slot::{name_slots_at, other_entry, written_key};
use crate::statement_key::statement_keys_at;
use crate::use_place::use_place;

/// Reads the places back from the HIR of the crate's impls.
#[cgp_impl(new ReadSlotsFromHir)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span}, HasNameSlotType.{open NameSlot})]
impl<'tcx> NameSlotLister {
    fn name_slots_at(&self, span: Span) -> Vec<NameSlot> {
        name_slots_at(self.tcx(), span)
    }
}

/// Reads the bound that a statement writes on its impl.
#[cgp_impl(new ReadStatementBounds)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasSpanType.{Span = Span},
    HasStatementKeyType.{open StatementKey},
)]
impl<'tcx> StatementKeyLister {
    fn statement_keys_at(&self, span: Span) -> Vec<StatementKey> {
        statement_keys_at(self.tcx(), span)
    }
}

/// Reads the key in the bound that a statement writes on its impl from the HIR.
#[cgp_impl(new CompareWithStatementBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span})]
impl<'tcx> StatementKeyRecognizer {
    fn is_statement_key(&self, impl_did: DefId, span: Span) -> bool {
        let tcx = self.tcx();
        let key = impl_did
            .as_local()
            .and_then(|local| key_of_statement(tcx, local));
        key.is_some_and(|key| same_range(key.span, span))
    }
}

/// Reads the key off the HIR of the entry's impl, each part of a path by its own span.
#[cgp_impl(new ReadKeyFromSource)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> WrittenKeyReader {
    fn written_key(&self, impl_did: DefId) -> Option<String> {
        written_key(self.tcx(), impl_did)
    }
}

/// Compares the keys and the `Self` types of the crate's entries.
#[cgp_impl(new CompareEntries)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> OtherEntryFinder {
    fn other_entry(&self, impl_did: DefId, item: DefId) -> OtherEntry {
        other_entry(self.tcx(), impl_did, item)
    }
}

/// Reads the headers of the crate's impls from the HIR.
#[cgp_impl(new ReadHeaderFromHir)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasSpanType.{Span = Span},
    HasProviderHeaderType.{open ProviderHeader},
)]
impl<'tcx> ProviderHeaderFinder {
    fn provider_header_at(&self, span: Span) -> Option<ProviderHeader> {
        provider_header_at(self.tcx(), span)
    }

    fn header_of_path_at(&self, span: Span) -> Option<ProviderHeader> {
        header_of_path_at(self.tcx(), span)
    }

    fn header_of_provider_at(&self, span: Span) -> Option<ProviderHeader> {
        header_of_provider_at(self.tcx(), span)
    }
}

/// Reads the key off the `IsProviderFor` impl at the same place.
#[cgp_impl(new ReadMarkerImplBeside)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> MarkedKeyReader {
    fn marked_key(&self, impl_did: DefId) -> Option<DefId> {
        marked_key(self.tcx(), impl_did)
    }
}

/// Finds the components through their provider traits: `#[cgp_component]` gives each a delegation
/// blanket that names the key, as [`provider_blanket_marker`] reads it.
#[cgp_impl(new SearchProviderTraits)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasComponentType.{open Component})]
impl<'tcx> ComponentLister {
    fn components(&self) -> Vec<Component> {
        let tcx = self.tcx();
        tcx.all_traits_including_private()
            .filter_map(|provider_trait| {
                let marker = provider_blanket_marker(tcx, provider_trait)?.ty_adt_def()?;
                Some(Component {
                    marker: marker.did(),
                    provider_trait,
                })
            })
            .collect()
    }
}

/// Finds the short name of each abstract type's key, as [`key_modules`] does.
#[cgp_impl(new SearchKeyModules)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasShortNameType.{open ShortName})]
impl<'tcx> ShortNameLister {
    fn short_names(&self) -> Vec<ShortName> {
        let tcx = self.tcx();
        tcx.all_traits_including_private()
            .filter_map(|provider_trait| {
                let marker = provider_blanket_marker(tcx, provider_trait)?.ty_adt_def()?;
                Some(ShortName {
                    alias: key_modules(tcx, marker.did())?.short_name,
                    marker: marker.did(),
                })
            })
            .collect()
    }
}

/// Finds the consumer trait through the provider trait of the key, as [`marker_to_consumer`] does.
#[cgp_impl(new FindConsumerOfMarker)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> KeyedConsumerFinder {
    fn consumer_trait_keyed_by(&self, item: DefId) -> Option<DefId> {
        let tcx = self.tcx();
        let marker = tcx.type_of(item).instantiate_identity().skip_norm_wip();
        marker_to_consumer(tcx, marker).map(|(consumer, _)| consumer)
    }
}

/// Searches the traits of every crate, and the types that the program could import.
#[cgp_impl(new SearchDefinitions)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> NamedDefinitionFinder {
    fn consumer_traits_named(&self, name: &str) -> Vec<DefId> {
        let tcx = self.tcx();
        tcx.all_traits_including_private()
            .filter(|&trait_did| {
                tcx.item_name(trait_did).as_str() == name && is_consumer_trait(tcx, trait_did)
            })
            .collect()
    }

    fn is_type_declared(&self, name: &str) -> bool {
        let tcx = self.tcx();
        let local = tcx.hir_crate_items(()).definitions().any(|local| {
            is_type_kind(tcx.def_kind(local)) && tcx.item_name(local.to_def_id()).as_str() == name
        });
        local
            || public_dependency_path(tcx, |kind, _, child_name| {
                is_type_kind(kind) && child_name.as_str() == name
            })
            .is_some()
    }
}

/// Reads the names off the impls that the compiler lists for the trait.
#[cgp_impl(new ListImplementors)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ProviderNameLister {
    fn provider_names(&self, provider_trait: DefId) -> Vec<String> {
        let tcx = self.tcx();
        tcx.trait_impls_of(provider_trait)
            .non_blanket_impls()
            .values()
            .flatten()
            .filter_map(|&impl_did| tcx.type_of(impl_did).skip_binder().ty_adt_def())
            .map(|provider| tcx.item_name(provider.did()).to_string())
            .collect()
    }
}

/// Prints with the compiler's own path printing.
#[cgp_impl(new PrintAsCompiler)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> RequirementPrinter {
    fn print_self_type(&self, impl_did: DefId) -> String {
        let self_ty = self.tcx().type_of(impl_did).instantiate_identity();
        self_ty.skip_norm_wip().to_string()
    }

    fn print_item(&self, item: DefId) -> String {
        self.tcx().def_path_str(item)
    }
}

/// Reads the names off the definition's generics.
#[cgp_impl(new ReadOwnGenerics)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ParamNameLister {
    fn param_names(&self, item: DefId) -> Vec<String> {
        let generics = self.tcx().generics_of(item);
        let is_self = |param: &ty::GenericParamDef| {
            generics.has_self
                && param.index == 0
                && matches!(param.kind, GenericParamDefKind::Type { .. })
        };
        generics
            .own_params
            .iter()
            .filter(|param| !is_self(param))
            .map(|param| param.name.to_string())
            .collect()
    }
}

/// Reads the `use` items of the module from the HIR.
#[cgp_impl(new ReadUseItems)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ScopeReader {
    fn is_imported_by_name(&self, item: DefId, owner: DefId) -> bool {
        let tcx = self.tcx();
        owner.as_local().is_some_and(|owner| {
            module_imports(tcx, tcx.parent_module_from_def_id(owner), item, false)
        })
    }

    fn is_in_scope(&self, item: DefId, owner: DefId) -> bool {
        let tcx = self.tcx();
        owner.as_local().is_some_and(|owner| {
            let module = tcx.parent_module_from_def_id(owner);
            item.as_local()
                .is_some_and(|item| tcx.parent_module_from_def_id(item) == module)
                || module_imports(tcx, module, item, true)
        })
    }
}

/// Searches the public modules of the item's crate, as [`hiding_crate`] does.
#[cgp_impl(new SearchDefiningCrate)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> HidingCrateFinder {
    fn hiding_crate(&self, item: DefId) -> Option<String> {
        hiding_crate(self.tcx(), item).map(|name| name.to_string())
    }
}

/// Searches the modules of the crates, as [`has_one_import_path`] does.
#[cgp_impl(new CountPathsInModules)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> ImportPathCounter {
    fn has_one_import_path(&self, item: DefId, owner: DefId) -> bool {
        let tcx = self.tcx();
        owner.as_local().is_some_and(|owner| {
            let module = tcx.parent_module_from_def_id(owner);
            has_one_import_path(tcx, item, module.to_local_def_id())
        })
    }
}

/// Reads the module's items and the line of the place from the source map.
#[cgp_impl(new FindFirstUse)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasSpanType.{Span = Span}, HasUsePlaceType.{open UsePlace})]
impl<'tcx> UsePlaceFinder {
    fn use_place(&self, owner: DefId) -> Option<UsePlace> {
        let tcx = self.tcx();
        use_place(tcx, tcx.parent_module_from_def_id(owner.as_local()?))
    }
}

/// Compares the expansions of the spans, and the files that the source map has them in.
#[cgp_impl(new CompareSourceFiles)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasSpanType.{Span = Span})]
impl<'tcx> EditablePlaceRecognizer {
    fn can_offer_fix(&self, span: Span) -> bool {
        span.can_be_used_for_suggestions()
    }

    fn can_edit_with(&self, edit: Span, name: Span) -> bool {
        let file = |span: Span| {
            let source_map = self.tcx().sess.source_map();
            source_map.lookup_source_file(span.lo()).name.clone()
        };
        !edit.from_expansion() && file(edit) == file(name)
    }
}

/// Reads the text before the impl's provider, or before the impl, from the source map. A provider
/// that the attribute holds is the impl's `Self` type, before the trait's name in the source.
#[cgp_impl(new ReadTextBeforeImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> AttributeReader {
    fn attribute_source(&self, impl_did: DefId) -> Option<AttributeSource> {
        let tcx = self.tcx();
        let ItemKind::Impl(imp) = tcx.hir_expect_item(impl_did.as_local()?).kind else {
            return None;
        };
        let source_map = tcx.sess.source_map();
        imp.of_trait?;
        let impl_span = tcx.def_span(impl_did);
        // In a macro of the program, the provider can be an argument of the call, which stands at
        // another place of the source than the attribute.
        if imp.self_ty.span.ctxt() == impl_span.ctxt() && imp.self_ty.span.lo() < impl_span.lo() {
            return Some(AttributeSource::HoldsProvider {
                provider: source_map.span_to_snippet(imp.self_ty.span).ok()?,
                before: source_map.span_to_prev_source(imp.self_ty.span).ok()?,
            });
        }
        let before = source_map.span_to_prev_source(impl_span).ok()?;
        Some(AttributeSource::AboveImpl { before })
    }
}

/// Whether an item of `kind` is a type a path can name.
fn is_type_kind(kind: DefKind) -> bool {
    matches!(
        kind,
        DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TyAlias | DefKind::ForeignTy
    )
}
