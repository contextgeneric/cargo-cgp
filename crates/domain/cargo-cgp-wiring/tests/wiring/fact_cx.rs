//! A fact context that answers from lists, in place of the compiler.

use cargo_cgp_facts::{
    BoundType, BoundTypeFinder, BoundTypeFinderComponent, DefIdTypeProviderComponent,
    HasBoundTypeType, HasDefIdType, HasTraitRefType, HasTyType, HasWiringEntryType, ItemNamer,
    ItemNamerComponent, KeyDescriber, KeyDescriberComponent, NilRecognizer, NilRecognizerComponent,
    PathSplitter, PathSplitterComponent, SymbolDecoder, SymbolDecoderComponent, TraitNamer,
    TraitNamerComponent, TraitRefTypeProviderComponent, TyPrinter, TyPrinterComponent,
    TyTypeProviderComponent, TypeNamer, TypeNamerComponent, WiringEntry, WiringEntryLister,
    WiringEntryListerComponent,
};
use cargo_cgp_wiring::{
    HasNamespaceLookupType, NamespaceLookup, NamespaceLookupReader, NamespaceLookupReaderComponent,
    PathRenderer, PathRendererComponent, RegisteredPathFinder, RegisteredPathFinderComponent,
    ShortNamePlace, ShortNamePlacer, ShortNamePlacerComponent,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

/// A type of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTy {
    /// A struct, by its name. One whose name ends in `Component` is a component's key.
    Named(&'static str),
    /// A primitive type.
    Primitive(&'static str),
    /// A type parameter. As a key, it stands for every key.
    Param(&'static str),
    /// A path of the segments.
    Path(&'static [TestTy]),
}

/// A bound that a test's program does not meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestBound {
    /// A lookup of the key in a namespace, for the table.
    Lookup(TestTy, TestTy),
    /// A lookup of an ordinary type in a namespace, as a loop over it makes one.
    TypeLookup,
    /// A lookup of the key in the wiring table, in the order of a lookup in a namespace.
    TableLookup(TestTy, TestTy),
    /// A bound on another trait.
    Ordinary,
}

/// The empty list, the payload of a variant without a field.
pub const NIL: TestTy = TestTy::Named("Nil");

/// A segment without a spelling, so a path with it has none either.
pub const UNSPELLED: TestTy = TestTy::Named("?");

/// The `@`-path of `segments`, or `None` when one of them has no spelling.
pub fn spell_path(segments: &[TestTy]) -> Option<String> {
    let names: Vec<&str> = segments
        .iter()
        .map(|segment| match *segment {
            UNSPELLED | TestTy::Path(_) => None,
            TestTy::Named(name) | TestTy::Primitive(name) | TestTy::Param(name) => Some(name),
        })
        .collect::<Option<_>>()?;
    Some(format!("@{}", names.join(".")))
}

/// The type `ty` as the compiler prints it, with a path by its constructor.
fn print(ty: TestTy) -> String {
    match ty {
        TestTy::Named(name) | TestTy::Primitive(name) | TestTy::Param(name) => name.to_owned(),
        TestTy::Path(segments) => {
            let segments: Vec<String> = segments.iter().map(|&segment| print(segment)).collect();
            format!("PathCons<{}>", segments.join(", "))
        }
    }
}

/// A program with `entries` as its wiring. The impl of an entry for every key is named after the
/// trait that bounds the key, and the impl of any other entry is `entry`.
#[derive(Clone, HasField)]
pub struct TestFactCx {
    pub entries: Vec<WiringEntry<TestFactCx>>,
}

/// The component of the tests that registers no path.
pub const DRAWER: TestTy = TestTy::Named("DrawerComponent");

/// Two components that register a path in `DefaultNamespace`.
pub const LOGGER: TestTy = TestTy::Named("LoggerComponent");
/// The other one, see [`LOGGER`].
pub const FILTER: TestTy = TestTy::Named("FilterComponent");
/// A component that has a default provider in `DefaultNamespace`, and so no path there.
pub const GREETER: TestTy = TestTy::Named("GreeterComponent");
/// The key of the abstract type `Scalar`, whose short name can be imported.
pub const SCALAR: TestTy = TestTy::Named("ScalarTypeProviderComponent");
/// The key of `Unit`, whose short name is in scope as `Length`.
pub const UNIT: TestTy = TestTy::Named("UnitTypeProviderComponent");
/// The key of `Taken`, whose short name is that of another item in scope.
pub const TAKEN: TestTy = TestTy::Named("TakenTypeProviderComponent");
/// The key of `Value` with an argument.
pub const VALUE: TestTy = TestTy::Named("shop::ValueTypeProviderComponent<NameTag>");
/// The key of `Hidden`, whose short name cannot be imported.
pub const HIDDEN: TestTy = TestTy::Named("HiddenTypeProviderComponent");
/// The key of `Old`, which has no short name.
pub const OLD: TestTy = TestTy::Named("OldTypeProviderComponent");
/// CGP's own namespace.
pub const DEFAULT_NAMESPACE: &str = "DefaultNamespace";
/// A table with arguments of its own, which a loop reads and no join does.
pub const LOOPED_TABLE: &str = "DefaultImpls1";

/// Answers each fact from the values above.
pub struct AnswerFromLists;

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy}, HasWiringEntryType.{open WiringEntry})]
impl WiringEntryLister {
    fn wiring_entries(
        &self,
        #[implicit] entries: &Vec<WiringEntry>,
        table: Ty,
    ) -> Vec<WiringEntry> {
        entries
            .iter()
            .filter(|entry| entry.table == table)
            .cloned()
            .collect()
    }

    fn local_wiring_entries(&self, #[implicit] entries: &Vec<WiringEntry>) -> Vec<WiringEntry> {
        entries.clone()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl KeyDescriber {
    fn describe_key(&self, key: Ty, impl_did: DefId) -> Option<WiringKey> {
        Some(match key {
            TestTy::Param(_) => WiringKey::Blanket(impl_did.to_owned()),
            TestTy::Path(segments) => WiringKey::Path(spell_path(segments)?),
            TestTy::Named(name) if name.ends_with("Component") => {
                WiringKey::Component(name.to_owned())
            }
            TestTy::Named(name) | TestTy::Primitive(name) => WiringKey::Type(name.to_owned()),
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl PathSplitter {
    fn split_path(&self, ty: Ty) -> Option<(Ty, Ty)> {
        match ty {
            TestTy::Path([first, rest @ ..]) => Some((*first, TestTy::Path(rest))),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl PathRenderer {
    fn render_path(&self, path: Ty) -> Option<String> {
        match path {
            TestTy::Path(segments) => spell_path(segments),
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TypeNamer {
    fn type_name(&self, ty: Ty) -> Option<String> {
        match ty {
            // A name that is printed with its module is declared without it.
            TestTy::Named(name) => name.rsplit("::").next().map(str::to_owned),
            TestTy::Path(_) => Some("PathCons".to_owned()),
            TestTy::Primitive(_) | TestTy::Param(_) => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl RegisteredPathFinder {
    fn registered_path(&self, key: Ty) -> Option<String> {
        match key {
            LOGGER => Some("@app.log.LoggerComponent".to_owned()),
            FILTER => Some("@app.log.filter.FilterComponent".to_owned()),
            _ => None,
        }
    }

    fn is_registered(&self, key: Ty) -> bool {
        matches!(key, LOGGER | FILTER | GREETER)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl TyPrinter {
    fn print_ty(&self, ty: Ty) -> String {
        print(ty)
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasDefIdType.{DefId = &'static str},
    HasTyType.{Ty = TestTy},
    HasBoundTypeType.{open BoundType},
)]
impl BoundTypeFinder {
    fn bound_type(&self, key: Ty) -> Option<BoundType> {
        let (consumer, assoc) = match key {
            SCALAR => ("HasScalarType", "Scalar"),
            UNIT => ("HasUnitType", "Unit"),
            TAKEN => ("HasTakenType", "Taken"),
            VALUE => ("HasValueType", "Value"),
            HIDDEN => ("HasHiddenType", "Hidden"),
            OLD => ("HasOldType", "Old"),
            _ => return None,
        };
        // The alias is known by the name of the type.
        let short_name = (key != OLD).then_some(assoc);
        Some(BoundType {
            consumer,
            assoc,
            short_name,
        })
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str}, HasTyType.{Ty = TestTy})]
impl ShortNamePlacer {
    fn short_name_place(&self, short_name: DefId, _table: Ty) -> ShortNamePlace {
        match short_name {
            "Unit" => ShortNamePlace::InScope("Length".to_owned()),
            "Taken" => ShortNamePlace::ByPath("crate::taken::Taken".to_owned()),
            "Hidden" => ShortNamePlace::OutOfReach,
            name => ShortNamePlace::Import {
                name: name.to_owned(),
                path: format!("crate::keys::{name}"),
            },
        }
    }
}

/// A segment of a path that starts in lower case is a name, as a macro reads it.
#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl SymbolDecoder {
    fn decode_symbol(&self, ty: Ty) -> Option<String> {
        match ty {
            TestTy::Named(name) if name.starts_with(char::is_lowercase) && !name.contains("::") => {
                Some(name.to_owned())
            }
            _ => None,
        }
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ItemNamer {
    fn item_name(&self, item: DefId) -> String {
        item.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl TraitNamer {
    fn trait_name(&self, trait_did: DefId) -> String {
        trait_did.to_owned()
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(HasTyType.{Ty = TestTy})]
impl NilRecognizer {
    fn is_nil(&self, ty: Ty) -> bool {
        ty == NIL
    }
}

#[cgp_impl(AnswerFromLists)]
#[use_type(
    HasTyType.{Ty = TestTy},
    HasTraitRefType.{TraitRef = TestBound},
    HasNamespaceLookupType.{open NamespaceLookup},
)]
impl NamespaceLookupReader {
    fn namespace_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup> {
        match bound {
            TestBound::Lookup(key, table) => Some(NamespaceLookup { key, table }),
            TestBound::TypeLookup | TestBound::TableLookup(..) | TestBound::Ordinary => None,
        }
    }

    fn table_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup> {
        match bound {
            TestBound::TableLookup(key, table) => Some(NamespaceLookup { key, table }),
            TestBound::Lookup(..) | TestBound::TypeLookup | TestBound::Ordinary => None,
        }
    }

    fn is_lookup(&self, bound: TraitRef) -> bool {
        bound != TestBound::Ordinary
    }
}

delegate_components! {
    TestFactCx {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.DefIdTypeProviderComponent: UseType<&'static str>,
        @cargo_cgp.facts.types.TyTypeProviderComponent: UseType<TestTy>,
        @cargo_cgp.facts.types.TraitRefTypeProviderComponent: UseType<TestBound>,
        @cargo_cgp.wiring: AnswerFromLists,
        [
            WiringEntryListerComponent,
            KeyDescriberComponent,
            PathSplitterComponent,
            TypeNamerComponent,
            TyPrinterComponent,
            NilRecognizerComponent,
            BoundTypeFinderComponent,
            SymbolDecoderComponent,
            ItemNamerComponent,
            TraitNamerComponent,
        ]: AnswerFromLists,
    }
}

/// The table that the tests ask about.
pub const APP: TestTy = TestTy::Named("App");
/// Another table of the program.
pub const OTHER: TestTy = TestTy::Named("Other");

/// The entry of `table` for `key`.
pub fn entry(table: TestTy, key: TestTy) -> WiringEntry<TestFactCx> {
    blanket_entry(table, key, "entry")
}

/// The entry of `table` for `key`, whose impl `trait_name` names, as it does where `key` stands for
/// every key.
pub fn blanket_entry(
    table: TestTy,
    key: TestTy,
    trait_name: &'static str,
) -> WiringEntry<TestFactCx> {
    WiringEntry::<TestFactCx> {
        impl_did: trait_name,
        table,
        key,
    }
}
