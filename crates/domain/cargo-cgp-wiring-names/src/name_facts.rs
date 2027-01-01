//! What the decisions on a wiring name that does not resolve ask of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cgp::prelude::*;

use crate::AttributeSource;

/// Where a name sits in the wiring, over the context's types.
#[cgp_module(HasNameSlotType)]
#[use_type(HasDefIdType.DefId)]
pub mod name_slot_types {
    use super::HasDefIdType;

    /// The key of a wiring entry, as the program writes it.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct EntryKey {
        /// The definition that the key names, such as a component's key or a struct. An `@`-path
        /// names the type that the macro writes it as. `None` for a key of another form, such as a
        /// tuple, for one that names nothing or a type without a definition, such as `u32`, and for
        /// a trait, which `trait_did` holds.
        pub item: Option<DefId>,
        /// The trait that the key names, where a type belongs.
        pub trait_did: Option<DefId>,
    }

    /// Where a name sits in the wiring.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum NameSlot {
        /// The name is the key of a wiring entry. The key names nothing when the name does not
        /// resolve.
        Key {
            /// The key.
            key: EntryKey,
            /// The impl that the entry stands for.
            impl_did: DefId,
        },
        /// The name is the value of a wiring entry, and resolves to nothing.
        Value {
            /// The key of the entry.
            key: EntryKey,
            /// The impl that the entry stands for.
            impl_did: DefId,
        },
        /// The name is the provider that a `#[cgp_impl]` header names, and resolves to nothing.
        CgpImplProvider,
        /// The name is a type inside the `@`-path of a key or a value (`@app.Missing`), and
        /// resolves to nothing.
        Inside {
            /// The key of the entry.
            key: EntryKey,
            /// The impl that the entry stands for.
            impl_did: DefId,
            /// Whether the path is the entry's value.
            in_value: bool,
            /// Whether the type is a segment of the path by itself, and not nested in one.
            whole_segment: bool,
        },
    }
}

/// The header of a provider's impl, over the context's types.
#[cgp_module(HasProviderHeaderType)]
#[use_type(HasDefIdType.DefId)]
pub mod provider_header_types {
    use super::HasDefIdType;

    /// The header of an impl of a provider trait.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ProviderHeader {
        /// The impl that it heads.
        pub impl_did: DefId,
        /// The trait's name as written, from which the macro derives the component.
        pub written: String,
        /// The text of each argument that the trait has in the impl, the context's place and the
        /// lifetimes included. `None` for one whose source is not at hand, and for a lifetime that
        /// the header leaves out.
        pub args: Vec<Option<String>>,
        /// The provider trait that the name resolves to.
        pub provider_trait: DefId,
        /// The key of the trait's component.
        pub marker: DefId,
    }
}

/// A component, over the context's types.
#[cgp_module(HasComponentType)]
#[use_type(HasDefIdType.DefId)]
pub mod component_types {
    use super::HasDefIdType;

    /// The two definitions of a component that a wiring entry needs.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Component {
        /// The key of the component.
        pub marker: DefId,
        /// The provider trait that the key wires.
        pub provider_trait: DefId,
    }
}

/// A short name, over the context's types.
#[cgp_module(HasShortNameType)]
#[use_type(HasDefIdType.DefId)]
pub mod short_name_types {
    use super::HasDefIdType;

    /// The short name of an abstract type's key, such as `scalar_type_provider::Scalar`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ShortName {
        /// The alias that has the name.
        pub alias: DefId,
        /// The key that it stands for.
        pub marker: DefId,
    }
}

/// A place for a `use` line, over the context's types.
#[cgp_module(HasUsePlaceType)]
#[use_type(HasSpanType.Span)]
pub mod use_place_types {
    use super::HasSpanType;

    /// Where a `use` line goes in a module.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct UsePlace {
        /// The empty place that the line fills.
        pub span: Span,
        /// The whitespace that the line starts with.
        pub indent: String,
        /// Whether another `use` line follows.
        pub before_use: bool,
    }
}

/// The key of a `type` statement, over the context's types.
#[cgp_module(HasStatementKeyType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod statement_key_types {
    use super::{HasDefIdType, HasTyType};

    /// What a `type` statement of a wiring table names.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum StatementKey {
        /// The key of an abstract type, which the statement can bind.
        Right,
        /// Another type.
        OtherType {
            /// The type.
            ty: Ty,
            /// The last name of the path that the program wrote, or `None` for a type that is no
            /// path, such as a tuple.
            name: Option<String>,
            /// The impl that the statement stands for.
            impl_did: DefId,
        },
        /// A trait, where a type belongs.
        Trait {
            /// The last name of the path that the program wrote.
            name: String,
            /// The impl that the statement stands for.
            impl_did: DefId,
        },
    }
}

/// Finding the `type` statements of the wiring by the place of their key.
#[cgp_component(StatementKeyLister)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasStatementKeyType.StatementKey)]
pub trait CanListStatementKeys {
    /// What each `type` statement names whose key covers exactly the bytes of `span`, in the order
    /// that the compiler lists the impls. In an `@`-path, the key is the first segment that is a
    /// type. A list and a group have a statement for each key.
    ///
    /// A `:` entry has none. Several statements share a place when one macro of the program writes
    /// them. An associated type that the program does not settle counts as right, since nothing
    /// tells what it stands for.
    ///
    /// Precondition: the compiler has read the impls of the crate, so the decision is not on an
    /// error of an earlier phase.
    fn statement_keys_at(&self, span: Span) -> Vec<StatementKey>;
}

/// Recognizing the key of a `type` statement before the compiler has read the impls.
#[cgp_component(StatementKeyRecognizer)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub trait CanRecognizeStatementKey {
    /// Whether the wiring entry of the impl `impl_did` is a `type` statement whose key covers
    /// exactly the bytes of `span`, also when the key names nothing. In an `@`-path, the key is the
    /// first segment that is a type.
    fn is_statement_key(&self, impl_did: DefId, span: Span) -> bool;
}

/// Finding where a name sits in the wiring.
#[cgp_component(NameSlotLister)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasNameSlotType.NameSlot)]
pub trait CanListNameSlots {
    /// Every place in the wiring that covers exactly the bytes of `span`, in the order that the
    /// compiler lists the impls. An entry's key comes before its value, and both before the types
    /// in their paths.
    ///
    /// Several impls share a place when one macro writes them: a `#[cgp_impl]` writes two, which
    /// both give the place of its provider, and a macro of the program can write several entries.
    /// The name can resolve in the module of one entry and not in that of another.
    /// A type in an argument that is no path, such as a provider's own, has no place, and neither
    /// has one in a tuple, nor the provider of an impl that names its context.
    fn name_slots_at(&self, span: Span) -> Vec<NameSlot>;
}

/// Reading how the program writes the key of an entry.
#[cgp_component(WrittenKeyReader)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadWrittenKey {
    /// The key of the wiring entry of the impl `impl_did` as the source has it, or `None` when the
    /// source is not at hand.
    ///
    /// An `@`-path reads as `@app.greeter`, with each of its segments as the source has it. Of a
    /// group in a path, only the segment of this entry is given, and the parameters that the path
    /// declares are left out. The answer needs no type of the program, so it is also given for a
    /// key that has a mistake of its own.
    ///
    /// Precondition: `impl_did` is the impl of a wiring entry of this crate.
    fn written_key(&self, impl_did: DefId) -> Option<String>;
}

/// For which types another entry than one at hand wires its component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OtherEntry {
    /// For none that the entry at hand is for.
    None,
    /// For some of them, as an entry of `App<u32>` does beside one of `App<T>`.
    ForSome,
    /// For the same type with the same arguments.
    ForSame,
}

/// Finding whether another entry wires the component of an entry.
#[cgp_component(OtherEntryFinder)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindOtherEntry {
    /// For which types of the entry of the impl `impl_did` another entry of this crate has the key
    /// `item`, the most that one does. An entry that names the key by a type alias counts.
    ///
    /// An entry for every key, such as a joined namespace, gives [`OtherEntry::ForSome`], also for
    /// the same type, since the key can be among those that it wires. Two types with parameters
    /// count as sharing one unless their other parts tell them apart.
    ///
    /// Precondition: `impl_did` is the impl of a wiring entry of this crate.
    fn other_entry(&self, impl_did: DefId, item: DefId) -> OtherEntry;
}

/// Finding the header of a provider's impl.
#[cgp_component(ProviderHeaderFinder)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasSpanType.Span, HasProviderHeaderType.ProviderHeader)]
pub trait CanFindProviderHeader {
    /// The header whose trait's name covers exactly the bytes of `span`, or `None` when none does.
    /// An impl of a trait that is no provider trait, such as a consumer trait, has no such header.
    ///
    /// The trait is read by what its path resolves to, so two components whose provider traits
    /// share a name stay apart. The calls of one macro write their headers at one place. Of these,
    /// the one of the call that `span` comes from is given, and else the first in the order of the
    /// crate's items.
    fn provider_header_at(&self, span: Span) -> Option<ProviderHeader>;

    /// The header whose trait's path covers exactly the bytes of `span`, from its first segment to
    /// the trait's name and without the arguments, or `None` when none does. Of several, one is
    /// chosen as [`provider_header_at`](Self::provider_header_at) does.
    fn header_of_path_at(&self, span: Span) -> Option<ProviderHeader>;

    /// The header of the impl of a provider trait whose provider is written on exactly the bytes of
    /// `span`, or `None` when none is. The attribute of a `#[cgp_impl]` holds that place, and the
    /// impl of a `#[cgp_provider]` does itself. Of several, one is chosen as
    /// [`provider_header_at`](Self::provider_header_at) does.
    fn header_of_provider_at(&self, span: Span) -> Option<ProviderHeader>;
}

/// Reading the key that a provider's macro gave its impl.
#[cgp_component(MarkedKeyReader)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadMarkedKey {
    /// The key of the `IsProviderFor` impl that a macro wrote beside the provider's impl
    /// `impl_did`, at the same place and for the same struct. It is the key that the attribute
    /// names, or else what the name that the header derives resolves to. `None` when no such impl
    /// is there, as for an impl without a macro. The impls that another call of the program's macro
    /// writes at the same place do not count.
    fn marked_key(&self, impl_did: DefId) -> Option<DefId>;
}

/// Listing the components that a program can reach.
#[cgp_component(ComponentLister)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasComponentType.Component)]
pub trait CanListComponents {
    /// Every component of this crate and of the crates that it reaches, private ones included.
    fn components(&self) -> Vec<Component>;
}

/// Listing the short names that a `type` statement can have.
#[cgp_component(ShortNameLister)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasShortNameType.ShortName)]
pub trait CanListShortNames {
    /// The short name of every abstract type's key that has one, of this crate and of the crates
    /// that it reaches, private ones included, whatever the module that holds it is called. A key
    /// of `cgp` 0.8.0 has none.
    fn short_names(&self) -> Vec<ShortName>;
}

/// Finding the consumer trait that a definition is the key of.
#[cgp_component(KeyedConsumerFinder)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindKeyedConsumer {
    /// The consumer trait of the component whose key is the definition `item`, or `None` when
    /// `item` is no component's key.
    ///
    /// Precondition: `item` is a type, or a parameter that stands for one.
    fn consumer_trait_keyed_by(&self, item: DefId) -> Option<DefId>;
}

/// Finding the definitions of a name.
#[cgp_component(NamedDefinitionFinder)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindNamedDefinitions {
    /// The consumer traits named `name`, among those of this crate and of the crates that it
    /// reaches.
    fn consumer_traits_named(&self, name: &str) -> Vec<DefId>;

    /// Whether a type named `name` is declared where this crate could import it from: in any
    /// module of the crate, or public in a crate that it depends on directly, under the name that
    /// the crate exports. A type is a struct, an enum, a union, or an alias. The search of a
    /// dependency goes six modules deep, the crate included.
    ///
    /// The answer walks the crate and its dependencies, so a decision asks once for each name.
    fn is_type_declared(&self, name: &str) -> bool;
}

/// Listing the providers of a component.
#[cgp_component(ProviderNameLister)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListProviderNames {
    /// The names of the structs, enums, and unions that implement the provider trait
    /// `provider_trait`, once for each impl. An impl for a type of another kind gives none, and
    /// neither does a blanket impl.
    fn provider_names(&self, provider_trait: DefId) -> Vec<String>;
}

/// Writing the parts of a requirement as the compiler's messages do, each path in its shortest
/// form.
///
/// The compiler works out which paths it can shorten at the first such print, which takes the lock
/// that the emitter holds. A decision therefore asks only while no diagnostic is being emitted, as
/// the plan after name resolution does.
#[cgp_component(RequirementPrinter)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanPrintRequirement {
    /// The type that the impl `impl_did` implements its trait for, as a message prints it.
    fn print_self_type(&self, impl_did: DefId) -> String;

    /// The trait or the key `item`, without arguments, as a message prints it.
    fn print_item(&self, item: DefId) -> String;
}

/// Listing the generic parameters of a definition.
#[cgp_component(ParamNameLister)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanListParamNames {
    /// The names of the generic parameters that `item` declares, in order: its lifetimes, each with
    /// its `'`, its types, and its constants. The `Self` of a trait is left out.
    fn param_names(&self, item: DefId) -> Vec<String>;
}

/// Reading what a module has in scope.
#[cgp_component(ScopeReader)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadScope {
    /// Whether the module that holds `owner` imports `item` by a `use` that names it, also in a
    /// list. An import under another name does not count, since `item` cannot be written by its own
    /// name then.
    fn is_imported_by_name(&self, item: DefId, owner: DefId) -> bool;

    /// Whether the module that holds `owner` has `item` without a path: it declares it, imports it
    /// by name, or imports all of a module that declares it or re-exports it under its own name.
    fn is_in_scope(&self, item: DefId, owner: DefId) -> bool;
}

/// Finding the crate that holds an item back.
#[cgp_component(HidingCrateFinder)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindHidingCrate {
    /// The name of the crate that defines `item` when it exports the item by no path, at any depth,
    /// or `None` when it does. An item of this crate has none.
    ///
    /// An exported item can still have no path to import it by, as one of a crate that this one
    /// does not depend on directly.
    fn hiding_crate(&self, item: DefId) -> Option<String>;
}

/// Counting the ways to import an item.
#[cgp_component(ImportPathCounter)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanCountImportPaths {
    /// Whether exactly one path imports `item` into the module that holds `owner`, so that an
    /// import leaves nothing to choose. The paths are those through the crate's own modules that
    /// the module can see, and the public ones of the crates that this one depends on directly, six
    /// modules deep, without those through the module that CGP's macros import from.
    fn has_one_import_path(&self, item: DefId, owner: DefId) -> bool;
}

/// Finding where a `use` line goes.
#[cgp_component(UsePlaceFinder)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasUsePlaceType.UsePlace)]
pub trait CanFindUsePlace {
    /// Where a `use` line goes in the module that holds `owner`: before the first `use` that the
    /// program wrote there without an attribute, or else before the module's first item. `None`
    /// when a macro wrote that place.
    ///
    /// The line takes the start of the line that it goes before, with the same indentation. When
    /// other code precedes the item on its line, the place is the item's own, without one.
    fn use_place(&self, owner: DefId) -> Option<UsePlace>;
}

/// Telling whether a fix can edit a place.
#[cgp_component(EditablePlaceRecognizer)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasSpanType.Span)]
pub trait CanRecognizeEditablePlace {
    /// Whether an editor can offer a fix on the name at `span`: no macro wrote it, or a derive did
    /// and the name points at a part of the program inside the derive's input.
    fn can_offer_fix(&self, span: Span) -> bool;

    /// Whether a fix of the name at `name` can edit the place `edit`: no macro wrote it, and it is
    /// in the same file.
    ///
    /// Precondition: `name` is a place that [`can_offer_fix`](Self::can_offer_fix) accepts.
    fn can_edit_with(&self, edit: Span, name: Span) -> bool;
}

/// Reading the attribute of a provider's impl.
#[cgp_component(AttributeReader)]
#[prefix(@cargo_cgp.wiring_names in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadAttribute {
    /// The source that the attribute of the impl `impl_did` is found in, or `None` when it is not
    /// at hand. The macro takes the attribute away, so only the source still has it.
    fn attribute_source(&self, impl_did: DefId) -> Option<AttributeSource>;
}
