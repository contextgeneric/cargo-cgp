//! A program with wiring, given as lists, in place of the compiler.

use std::cell::RefCell;

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{
    BoundType, ByteRangeReader, ByteRangeReaderComponent, ComponentKeyReader,
    ComponentKeyReaderComponent, ConsumerTraitFinder, ConsumerTraitFinderComponent,
    DefIdTypeProviderComponent, HasBoundTypeType, HasDefIdType, HasSpanType, HasTyType,
    ImportPathFinder, ImportPathFinderComponent, ItemNamer, ItemNamerComponent, KeyedTraitFinder,
    KeyedTraitFinderComponent, LifetimeTyPrinter, LifetimeTyPrinterComponent, ProviderTraitFinder,
    ProviderTraitFinderComponent, ShortNameFinder, ShortNameFinderComponent, SourceTextReader,
    SourceTextReaderComponent, SpanTypeProviderComponent, TyTypeProviderComponent, TypeNamer,
    TypeNamerComponent,
};
use cargo_cgp_wiring_names::{
    AttributeReader, AttributeReaderComponent, AttributeSource, Component, ComponentLister,
    ComponentListerComponent, EditablePlaceRecognizer, EditablePlaceRecognizerComponent, EntryKey,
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

/// A place in the source: where it starts, and its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At(pub u32, pub &'static str);

/// One component of a program, by the paths of its three definitions.
#[derive(Debug, Clone, Copy)]
pub struct Trio {
    pub consumer: &'static str,
    pub provider_trait: &'static str,
    pub marker: &'static str,
}

/// The component of `CanGreet`, which the module `shop` declares.
pub const GREETER: Trio = Trio {
    consumer: "shop::CanGreet",
    provider_trait: "shop::Greeter",
    marker: "shop::GreeterComponent",
};

/// What the compiler says of a program. A definition is its path, and a type is the path of its
/// definition.
#[derive(Clone, Default, HasField)]
pub struct NamesCx {
    pub slots: Vec<(At, NameSlot<NamesCx>)>,
    /// The `type` statements, each by the place of its key.
    pub statements: Vec<(At, StatementKey<NamesCx>)>,
    /// The places that are the key of a `type` statement, whether the key names something or not.
    pub statement_keys: Vec<At>,
    /// The short names of the program, each with its key.
    pub short_names_of_keys: Vec<ShortName<NamesCx>>,
    /// The abstract types whose key has a short name.
    pub short_names: Vec<BoundType<NamesCx>>,
    pub headers: Vec<(At, ProviderHeader<NamesCx>)>,
    /// The headers by the place of their trait's path.
    pub path_headers: Vec<(At, ProviderHeader<NamesCx>)>,
    /// The headers by the place of their provider.
    pub provider_headers: Vec<(At, ProviderHeader<NamesCx>)>,
    /// The key that the macro of a provider's impl marked it for, by the impl.
    pub marked: Vec<(&'static str, &'static str)>,
    /// The keys that an entry elsewhere wires, each with its context and for how many of its types.
    pub other_entries: Vec<(&'static str, &'static str, OtherEntry)>,
    /// The key of each entry as the program writes it.
    pub written_key: &'static str,
    pub trios: Vec<Trio>,
    /// The names of the types that the program could import.
    pub declared: Vec<&'static str>,
    /// The providers, each with its provider trait.
    pub providers: Vec<(&'static str, &'static str)>,
    /// The generic parameters of a definition, for one that has some.
    pub params: Vec<(&'static str, Vec<&'static str>)>,
    /// What the module of the wiring has in scope, and whether by an import that names it.
    pub scope: Vec<(&'static str, bool)>,
    /// The definitions that no path imports.
    pub unreachable: Vec<&'static str>,
    /// The definitions that their crate does not export, each with the crate.
    pub private: Vec<(&'static str, &'static str)>,
    /// The definitions that more than one path imports.
    pub several_paths: Vec<&'static str>,
    pub use_place: Option<UsePlace<NamesCx>>,
    pub attribute: Option<AttributeSource>,
    /// The places that a macro of the program wrote.
    pub by_macro: Vec<At>,
    /// The questions that search the whole program, in the order asked.
    pub searches: RefCell<Vec<String>>,
}

/// The program with `trios` alone, whose module has a place for a `use` line.
pub fn program(trios: &[Trio]) -> NamesCx {
    NamesCx {
        trios: trios.to_vec(),
        written_key: "GreeterComponent",
        use_place: Some(UsePlace::<NamesCx> {
            span: At(0, ""),
            indent: "    ".to_owned(),
            before_use: true,
        }),
        ..NamesCx::default()
    }
}

/// A key that names the definition `item`.
pub fn key(item: Option<&'static str>) -> EntryKey<NamesCx> {
    EntryKey::<NamesCx> {
        item,
        trait_did: None,
    }
}

/// The last segment of the path `item`.
pub fn last(item: &str) -> &str {
    item.rsplit("::").next().unwrap_or(item)
}

/// Answers each fact from the lists.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = At}, HasNameSlotType.{open NameSlot}
)]
impl NameSlotLister for NamesCx {
    fn name_slots_at(&self, span: Span) -> Vec<NameSlot> {
        let slots = self.slots.iter().filter(|(at, _)| at.0 == span.0);
        slots.map(|(_, slot)| *slot).collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = &'static str},
    HasSpanType.{Span = At},
    HasStatementKeyType.{open StatementKey},
)]
impl StatementKeyLister for NamesCx {
    fn statement_keys_at(&self, span: Span) -> Vec<StatementKey> {
        let keys = self.statements.iter().filter(|(at, _)| at.0 == span.0);
        keys.map(|(_, key)| key.clone()).collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = At})]
impl StatementKeyRecognizer {
    fn is_statement_key(
        &self,
        #[implicit] statement_keys: &Vec<At>,
        _impl_did: DefId,
        span: Span,
    ) -> bool {
        statement_keys.contains(&span)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasShortNameType.{open ShortName})]
impl ShortNameLister for NamesCx {
    fn short_names(&self) -> Vec<ShortName> {
        self.searches.borrow_mut().push("short names".to_owned());
        self.short_names_of_keys.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasBoundTypeType.{open BoundType})]
impl ShortNameFinder for NamesCx {
    fn short_names_called(&self, name: &str) -> Vec<BoundType> {
        self.searches.borrow_mut().push(name.to_owned());
        let of_name = self
            .short_names
            .iter()
            .filter(|bound| last(bound.assoc) == name);
        of_name.cloned().collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl KeyedTraitFinder {
    fn provider_trait_keyed_by(&self, #[implicit] trios: &Vec<Trio>, key: Ty) -> Option<DefId> {
        let trio = trios.iter().find(|trio| trio.marker == key)?;
        Some(trio.provider_trait)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ConsumerTraitFinder {
    fn consumer_trait_of(
        &self,
        #[implicit] trios: &Vec<Trio>,
        provider_did: DefId,
        _skip: Option<DefId>,
    ) -> Option<DefId> {
        let trio = trios
            .iter()
            .find(|trio| trio.provider_trait == provider_did)?;
        Some(trio.consumer)
    }
}

/// Prints a type by its whole path.
#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = &'static str})]
impl LifetimeTyPrinter {
    fn print_ty_with_lifetimes(&self, ty: Ty) -> String {
        ty.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl WrittenKeyReader for NamesCx {
    fn written_key(&self, _impl_did: DefId) -> Option<String> {
        Some(self.written_key.to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl OtherEntryFinder for NamesCx {
    fn other_entry(&self, impl_did: DefId, item: DefId) -> OtherEntry {
        let entries = self.other_entries.iter();
        let of_key = entries.filter(|(context, key, _)| (*context, *key) == (impl_did, item));
        of_key
            .map(|(.., other)| *other)
            .max()
            .unwrap_or(OtherEntry::None)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasSpanType.{Span = At},
    HasProviderHeaderType.{open ProviderHeader},
)]
impl ProviderHeaderFinder for NamesCx {
    fn provider_header_at(&self, span: Span) -> Option<ProviderHeader> {
        let mut headers = self.headers.iter();
        headers
            .find(|(at, _)| at.0 == span.0)
            .map(|(_, header)| header.clone())
    }

    fn header_of_path_at(&self, span: Span) -> Option<ProviderHeader> {
        let mut headers = self.path_headers.iter();
        headers
            .find(|(at, _)| at.0 == span.0)
            .map(|(_, header)| header.clone())
    }

    fn header_of_provider_at(&self, span: Span) -> Option<ProviderHeader> {
        let mut headers = self.provider_headers.iter();
        headers
            .find(|(at, _)| at.0 == span.0)
            .map(|(_, header)| header.clone())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl MarkedKeyReader for NamesCx {
    fn marked_key(&self, impl_did: DefId) -> Option<DefId> {
        let mut marked = self.marked.iter();
        marked.find(|(of, _)| *of == impl_did).map(|(_, key)| *key)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasComponentType.{open Component})]
impl ComponentLister for NamesCx {
    fn components(&self) -> Vec<Component> {
        self.searches.borrow_mut().push("components".to_owned());
        let trios = self.trios.iter();
        trios
            .map(|trio| Component {
                marker: trio.marker,
                provider_trait: trio.provider_trait,
            })
            .collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl KeyedConsumerFinder {
    fn consumer_trait_keyed_by(&self, #[implicit] trios: &Vec<Trio>, item: DefId) -> Option<DefId> {
        let trio = trios.iter().find(|trio| trio.marker == item)?;
        Some(trio.consumer)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl NamedDefinitionFinder for NamesCx {
    fn consumer_traits_named(&self, name: &str) -> Vec<DefId> {
        let consumers = self.trios.iter().map(|trio| trio.consumer);
        consumers
            .filter(|consumer| last(consumer) == name)
            .collect()
    }

    fn is_type_declared(&self, name: &str) -> bool {
        self.searches.borrow_mut().push(name.to_owned());
        self.declared.contains(&name)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderNameLister {
    fn provider_names(
        &self,
        #[implicit] providers: &Vec<(&'static str, &'static str)>,
        provider_trait: DefId,
    ) -> Vec<String> {
        let of_trait = providers.iter().filter(|(_, of)| *of == provider_trait);
        of_trait.map(|(name, _)| (*name).to_owned()).collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl RequirementPrinter {
    /// An impl is named by the context that it is for.
    fn print_self_type(&self, impl_did: DefId) -> String {
        impl_did.to_owned()
    }

    /// An item whose name another one has goes by its whole path, as in the compiler's messages.
    fn print_item(
        &self,
        #[implicit] marked: &Vec<(&'static str, &'static str)>,
        item: DefId,
    ) -> String {
        let is_taken = |(_, key): &(&str, DefId)| *key != item && last(key) == last(item);
        if marked.iter().any(is_taken) {
            item.to_owned()
        } else {
            last(item).to_owned()
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ParamNameLister {
    fn param_names(
        &self,
        #[implicit] params: &Vec<(&'static str, Vec<&'static str>)>,
        item: DefId,
    ) -> Vec<String> {
        let of_item = params.iter().filter(|(of, _)| *of == item);
        of_item
            .flat_map(|(_, names)| names.iter().map(|name| (*name).to_owned()))
            .collect()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ScopeReader for NamesCx {
    fn is_imported_by_name(&self, item: DefId, _owner: DefId) -> bool {
        self.scope.contains(&(item, true))
    }

    fn is_in_scope(&self, item: DefId, _owner: DefId) -> bool {
        self.scope.iter().any(|(known, _)| *known == item)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ImportPathFinder for NamesCx {
    fn import_path(&self, item: DefId, _owner: Option<DefId>) -> Option<String> {
        let is_private = self.private.iter().any(|(known, _)| *known == item);
        let is_reachable = !is_private && !self.unreachable.contains(&item);
        is_reachable.then(|| format!("crate::{item}"))
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl HidingCrateFinder {
    fn hiding_crate(
        &self,
        #[implicit] private: &Vec<(&'static str, &'static str)>,
        item: DefId,
    ) -> Option<String> {
        let mut hidden = private.iter().filter(|(known, _)| *known == item);
        hidden.next().map(|(_, by)| (*by).to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ImportPathCounter for NamesCx {
    fn has_one_import_path(&self, item: DefId, _owner: DefId) -> bool {
        !self.unreachable.contains(&item) && !self.several_paths.contains(&item)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str}, HasSpanType.{Span = At}, HasUsePlaceType.{open UsePlace}
)]
impl UsePlaceFinder for NamesCx {
    fn use_place(&self, _owner: DefId) -> Option<UsePlace> {
        self.use_place.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasSpanType.{Span = At})]
impl EditablePlaceRecognizer for NamesCx {
    fn can_offer_fix(&self, span: Span) -> bool {
        !self.by_macro.contains(&span)
    }

    fn can_edit_with(&self, edit: Span, _name: Span) -> bool {
        !self.by_macro.contains(&edit)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl AttributeReader for NamesCx {
    fn attribute_source(&self, _impl_did: DefId) -> Option<AttributeSource> {
        self.attribute.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        last(item).to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = &'static str})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        Some(last(ty).to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ProviderTraitFinder {
    fn provider_trait_of(&self, #[implicit] trios: &Vec<Trio>, trait_did: DefId) -> Option<DefId> {
        let trio = trios.iter().find(|trio| trio.consumer == trait_did)?;
        Some(trio.provider_trait)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = &'static str})]
impl ComponentKeyReader {
    fn component_key_of(&self, #[implicit] trios: &Vec<Trio>, trait_did: DefId) -> Option<Ty> {
        let trio = trios.iter().find(|trio| trio.provider_trait == trait_did)?;
        Some(trio.marker)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasSpanType.{Span = At})]
impl SourceTextReader {
    fn source_text(&self, span: Span) -> Option<String> {
        Some(span.1.to_owned())
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasSpanType.{Span = At})]
impl ByteRangeReader {
    fn byte_range(span: Span) -> ByteRange {
        let len = u32::try_from(span.1.len()).expect("a short text");
        ByteRange {
            lo: span.0,
            hi: span.0 + len,
        }
    }
}

delegate_components! {
    NamesCx {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.SpanTypeProviderComponent: UseType<At>,
        @cargo_cgp.wiring_names: AnswerFromLists,
        [
            ImportPathFinderComponent,
            ItemNamerComponent,
            TypeNamerComponent,
            ProviderTraitFinderComponent,
            ComponentKeyReaderComponent,
            SourceTextReaderComponent,
            ByteRangeReaderComponent,
            ShortNameFinderComponent,
            KeyedTraitFinderComponent,
            ConsumerTraitFinderComponent,
            LifetimeTyPrinterComponent,
        ]: AnswerFromLists,
    }
}
