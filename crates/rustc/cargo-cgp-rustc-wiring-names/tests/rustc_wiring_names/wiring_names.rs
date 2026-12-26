//! The questions on a wiring name that does not resolve, answered by the compiler's context.
//!
//! The harness stops after name resolution here, as the tool's own pass over these names runs then,
//! so a source can hold a name that nothing declares.

use cargo_cgp_facts::{CanNameItem as _, CanReadSourceText as _};
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_testing::{definition_of, last_place_of};
use cargo_cgp_wiring_names::{
    AttributePlace, AttributeSource, CanFindKeyedConsumer as _, CanFindNamedDefinitions as _,
    CanFindOtherEntry as _, CanFindProviderHeader as _, CanFindUsePlace as _,
    CanListComponents as _, CanListNameSlots as _, CanListParamNames as _,
    CanListProviderNames as _, CanPrintRequirement as _, CanReadAttribute as _,
    CanReadMarkedKey as _, CanReadScope as _, CanReadWrittenKey as _,
    CanRecognizeEditablePlace as _, NameSlot, OtherEntry,
};
use rustc_span::BytePos;
use rustc_span::def_id::DefId;

use crate::rustc_wiring_names::support::{ReaderCx, trait_named, with_names};

/// The impls of `trait_name` in the program for a type whose text is `for_type`, in its order.
fn impls_of(cx: ReaderCx<'_>, trait_name: &str, for_type: &str) -> Vec<DefId> {
    let impls = cx.tcx.hir_crate_items(()).definitions().filter(|&local| {
        let rustc_hir::def::DefKind::Impl { of_trait: true } = cx.tcx.def_kind(local) else {
            return false;
        };
        let item = cx.tcx.hir_expect_item(local).expect_impl();
        let of = item
            .of_trait
            .expect("the impl is of a trait")
            .trait_ref
            .path;
        let name = of.segments.last().map(|segment| segment.ident.to_string());
        name.as_deref() == Some(trait_name)
            && cx.source_text(item.self_ty.span).as_deref() == Some(for_type)
    });
    impls.map(|local| local.to_def_id()).collect()
}

/// The first of [`impls_of`].
fn impl_of(cx: ReaderCx<'_>, trait_name: &str, for_type: &str) -> DefId {
    let impls = impls_of(cx, trait_name, for_type);
    *impls.first().expect("the program has the impl")
}

/// What a place in the wiring is, with the key's text, the definition that the key names, and, for
/// a type in a path, whether it is in the value and whether it is a whole segment.
fn read_slots(cx: ReaderCx<'_>, source: &str, text: &str) -> Vec<String> {
    let name = |item: Option<DefId>| item.map(|item| cx.item_name(item));
    let slots = cx.name_slots_at(last_place_of(cx.tcx, source, text));
    let read = slots.into_iter().map(|slot| match slot {
        NameSlot::<ReaderCx<'_>>::Key { key, .. } => {
            format!("key {:?} trait {:?}", name(key.item), name(key.trait_did))
        }
        NameSlot::<ReaderCx<'_>>::Value { key, impl_did } => {
            let text = cx.written_key(impl_did).expect("the key's source");
            format!("value of `{text}` {:?}", name(key.item))
        }
        NameSlot::<ReaderCx<'_>>::CgpImplProvider => "provider".to_owned(),
        NameSlot::<ReaderCx<'_>>::Inside {
            in_value,
            whole_segment,
            ..
        } => format!("inside, value {in_value}, whole {whole_segment}"),
    });
    read.collect()
}

/// Check that the names of `items` are at the places `expected`, each a text and what it is.
fn check_slots(items: &str, expected: &[(&str, &[&str])]) {
    with_names(items, |cx, source| {
        for (text, slots) in expected {
            assert_eq!(read_slots(cx, source, text), *slots, "`{text}`");
        }
    });
}

// Property: a key is found by its place, resolved or not, with what it names, and a value when it
//   resolves to nothing. A type in a provider's own arguments has no place.
#[test]
fn a_name_is_found_as_the_key_or_the_value_of_an_entry() {
    check_slots(
        "use cgp::prelude::*;
        use shop::{CanGreet, GreeterComponent};
        pub struct Person;
        delegate_components! { Person {
            GreeterComponent: GreetNobody,
            MissingComponent: UseType<Lost>,
            CanGreet: GreetTrait,
            u32: GreetNumber,
            u64: Person,
        } }",
        &[
            (
                "GreeterComponent",
                &["key Some(\"GreeterComponent\") trait None"],
            ),
            ("Person", &[]),
            (
                "GreetNobody",
                &["value of `GreeterComponent` Some(\"GreeterComponent\")"],
            ),
            ("MissingComponent", &["key None trait None"]),
            ("GreetTrait", &["value of `CanGreet` None"]),
            ("GreetNumber", &["value of `u32` None"]),
            ("Lost", &[]),
        ],
    );
    check_slots(
        "use cgp::prelude::*;
        use shop::CanGreet as Hello;
        pub struct Person;
        delegate_components! { Person { Hello: GreetTrait } }",
        &[("Hello", &["key None trait Some(\"CanGreet\")"])],
    );
}

// Property: a key names the definition of its type, which for an `@`-path is the type that the
//   macro writes it as, and a tuple names none.
#[test]
fn a_key_names_the_definition_of_its_type() {
    let items = "use cgp::prelude::*;
        pub struct Text;
        pub struct Person;
        delegate_components! { Person {
            Text: GreetText,
            @app.Text: GreetPath,
            (Text, u8): GreetPair,
        } }";
    with_names(items, |cx, source| {
        for (value, expected) in [
            ("GreetText", Some("Text")),
            ("GreetPath", Some("PathCons")),
            ("GreetPair", None),
        ] {
            let slots = cx.name_slots_at(last_place_of(cx.tcx, source, value));
            let [NameSlot::<ReaderCx<'_>>::Value { key, .. }] = slots[..] else {
                panic!("`{value}` is the value of one entry");
            };
            let item = key.item.map(|item| cx.item_name(item));
            assert_eq!(item.as_deref(), expected, "`{value}`");
        }
    });
}

// Property: a key reads as the program writes it, a path by its segments, and each path of a group
//   by its own. A segment that does not resolve, or that lacks its arguments, reads too.
#[test]
fn a_key_reads_as_the_program_writes_it() {
    let items = "use cgp::prelude::*;
        pub struct Wrap<T>(pub T);
        pub struct Person;
        macro_rules! wire {
            ($name:ident) => { delegate_components! { Person { @app.$name.fixed: InMacro } } };
        }
        wire!(Wrap);
        delegate_components! { Person {
            Vec< u8 >: Plain,
            @app.greeter: Symbols,
            @app.{ u8, u16.last }: Grouped,
            @app.<T> Wrap<T>: Generic,
            <'a> @app.std::option::Option<&'a str>.(u8, u16): Types,
            @Missing.Wrap: Mistaken,
            @app.Symbol!(\"Big\").r#type: Strings,
        } }";
    with_names(items, |cx, source| {
        for (value, expected) in [
            ("Plain", vec!["Vec< u8 >"]),
            ("Symbols", vec!["@app.greeter"]),
            ("Grouped", vec!["@app.u8", "@app.u16.last"]),
            ("Generic", vec!["@app.Wrap<T>"]),
            ("Types", vec!["@app.std::option::Option<&'a str>.(u8, u16)"]),
            ("Mistaken", vec!["@Missing.Wrap"]),
            ("Strings", vec!["@app.Symbol!(\"Big\").r#type"]),
            ("InMacro", vec!["@app.Wrap.fixed"]),
        ] {
            let slots = cx.name_slots_at(last_place_of(cx.tcx, source, value));
            let keys = slots.into_iter().map(|slot| match slot {
                NameSlot::<ReaderCx<'_>>::Value { impl_did, .. } => cx.written_key(impl_did),
                _ => panic!("`{value}` is the value of an entry"),
            });
            let keys: Option<Vec<String>> = keys.collect();
            assert_eq!(keys.expect("the source"), expected, "`{value}`");
        }
    });
}

// Property: a type in an `@`-path is found when it resolves to nothing, with the side of the entry
//   and whether it is a segment by itself. One in a tuple has no place.
#[test]
fn a_name_is_found_inside_a_path() {
    check_slots(
        "use cgp::prelude::*;
        use shop::{GreeterComponent, GreetHello};
        pub struct Person;
        delegate_components! { Person {
            @app.WholeType: GreetHello,
            @app.Vec<NestedType>: GreetHello,
            @app.(TupleType, u8): GreetHello,
            GreeterComponent => @app.ValueType,
        } }",
        &[
            ("WholeType", &["inside, value false, whole true"]),
            ("NestedType", &["inside, value false, whole false"]),
            ("TupleType", &[]),
            ("ValueType", &["inside, value true, whole true"]),
        ],
    );
}

// Property: the provider of a `#[cgp_impl]` is found when it resolves to nothing, once in each of
//   the two impls that the macro writes. One that resolves has no place, and neither has one whose
//   impl names its context.
#[test]
fn a_provider_that_resolves_to_nothing_is_found_in_its_header() {
    check_slots(
        "use cgp::prelude::*;
        use shop::{Greeter, GreeterComponent};
        pub struct Known;
        #[cgp_impl(Unknown)]
        impl Greeter { fn greet(&self) {} }
        #[cgp_impl(Known)]
        impl Greeter { fn greet(&self) {} }
        #[cgp_impl(Explicit)]
        impl<Context> Greeter for Context { fn greet(&self) {} }",
        &[
            ("Unknown", &["provider", "provider"]),
            ("Known", &[]),
            ("Explicit", &[]),
        ],
    );
}

// Property: entries that one macro of the program writes give one place each.
#[test]
fn the_entries_of_one_macro_share_a_place() {
    let value = "value of `GreeterComponent` Some(\"GreeterComponent\")";
    check_slots(
        "use cgp::prelude::*;
        use shop::GreeterComponent;
        pub struct Person;
        pub struct Robot;
        macro_rules! wire { ($($context:ident)*) => { $(
            delegate_components! { $context { GreeterComponent: GreetNobody } }
        )* } }
        wire! { Person Robot }",
        &[("GreetNobody", &[value, value])],
    );
}

// Property: another entry counts for the same type with the same arguments when it has the
//   component as its key, or an alias of it, and for some types when an instance of both contexts
//   exists. A joined namespace counts for some types. A key that does not resolve, one in a path,
//   and one that is an alias of another type do not count.
#[test]
fn another_entry_counts_for_the_types_that_it_shares() {
    let items = "use cgp::prelude::*;
        use shop::{GreeterComponent, GreetHello};
        pub struct Twice;
        delegate_components! { Twice { GreeterComponent: GreetHello, Missing: GreetHello } }
        pub type Salute = GreeterComponent;
        pub type Number = u8;
        pub struct Aliased;
        delegate_components! { Aliased { Salute: GreetHello, Missing: GreetHello } }
        pub struct Counted;
        delegate_components! { Counted { Number: GreetHello, Missing: GreetHello } }
        pub struct Once;
        delegate_components! { Once { Missing: GreetHello } }
        pub struct Path;
        delegate_components! { Path { Missing: GreetHello, @app.GreeterComponent: GreetHello } }
        cgp_namespace! { new Names { GreeterComponent: GreetHello } }
        pub struct Joined;
        delegate_components! { Joined { namespace Names; Missing: GreetHello } }
        pub struct Of<T>(T);
        delegate_components! { Of<u8> { Missing: GreetHello } }
        delegate_components! { Of<u16> { GreeterComponent: GreetHello, Missing: GreetHello } }
        pub struct Any<T>(T);
        delegate_components! { Any<u16> { GreeterComponent: GreetHello } }
        delegate_components! { <T> Any<T> { Missing: GreetHello } }
        delegate_components! { <T> Any<Vec<T>> { Missing: GreetHello } }
        pub struct AnyJoined<T>(T);
        delegate_components! { AnyJoined<Vec<u16>> { namespace Names; } }
        delegate_components! { <T> AnyJoined<Vec<T>> { Missing: GreetHello } }
        delegate_components! { AnyJoined<u8> { Missing: GreetHello } }";
    with_names(items, |cx, _| {
        let greeter = definition_of(cx.tcx, "shop::GreeterComponent");
        for (context, expected) in [
            ("Twice", OtherEntry::ForSame),
            ("Aliased", OtherEntry::ForSame),
            ("Counted", OtherEntry::None),
            ("Once", OtherEntry::None),
            ("Path", OtherEntry::None),
            ("Joined", OtherEntry::ForSome),
            ("Of<u8>", OtherEntry::None),
            ("Of<u16>", OtherEntry::ForSame),
            ("Any<T>", OtherEntry::ForSome),
            ("Any<Vec<T>>", OtherEntry::None),
            ("AnyJoined<Vec<T>>", OtherEntry::ForSome),
            ("AnyJoined<u8>", OtherEntry::None),
        ] {
            let entries: Vec<DefId> = impls_of(cx, "DelegateComponent", context);
            let missing = *entries.last().expect("the context has an entry");
            let missing = if context == "Path" {
                entries[0]
            } else {
                missing
            };
            assert_eq!(cx.other_entry(missing, greeter), expected, "`{context}`");
        }
        let only = impls_of(cx, "DelegateComponent", "Twice")[0];
        let itself = cx.other_entry(only, greeter);
        assert_eq!(itself, OtherEntry::None, "the entry itself");
    });
}

// Property: a header is found by its trait's name, with the name as written, the arguments that the
//   trait has in the impl, and what the trait resolves to. Any other place, and a trait that is no
//   provider trait, has none.
#[test]
fn a_header_is_found_by_its_provider_trait() {
    with_names(
        "use cgp::prelude::*;
        use shop::{CanGreet, Reader as Reading, GreeterComponent};
        pub struct ReadText;
        #[cgp_impl(ReadText)]
        impl<'b> Reading<'b, Vec<u8>> { fn read(&self, _from: &'b Vec<u8>) {} }
        impl CanGreet for ReadText { fn greet(&self) {} }",
        |cx, source| {
            // The name of the trait comes before its arguments.
            let whole = last_place_of(cx.tcx, source, "Reading<'b");
            let name = whole.with_hi(whole.lo() + BytePos(7));
            let header = cx.provider_header_at(name).expect("a header is there");
            assert_eq!(header.written, "Reading");
            let args: Vec<_> = header.args.iter().map(Option::as_deref).collect();
            assert_eq!(args.len(), 3, "{args:?}");
            assert_eq!((args[0], args[2]), (Some("'b"), Some("Vec<u8>")));
            assert_eq!(cx.item_name(header.provider_trait), "Reader");
            assert_eq!(cx.item_name(header.marker), "ReaderComponent");
            assert!(cx.provider_header_at(whole).is_none(), "a longer place");
            let trait_name = last_place_of(cx.tcx, source, "CanGreet for")
                .with_hi(last_place_of(cx.tcx, source, "CanGreet for").lo() + BytePos(8));
            assert!(cx.provider_header_at(trait_name).is_none(), "a consumer");
        },
    );
}

// Property: a header is found by its provider's name, which stands in the attribute of a
//   `#[cgp_impl]` and in the impl under a `#[cgp_provider]`. The key that the macro marked the
//   provider for is the one that the attribute names, or else what the derived name resolves to
//   there. An impl without a macro has none, and neither does one of a consumer trait.
// Concern: a provider can have several impls, each marked for a key of its own.
// Handled: the impl of the marker is the one at the same place.
#[test]
fn a_provider_is_marked_for_the_key_that_its_macro_read() {
    with_names(
        "pub mod here {
            use cgp::prelude::*;
            use crate::shop::{CanGreet, Greeter};
            pub struct GreeterComponent;
            pub struct InAttribute;
            #[cgp_impl(InAttribute)]
            impl Greeter { fn greet(&self) {} }
            pub struct InImpl;
            #[cgp_provider]
            impl<Context> Greeter<Context> for InImpl { fn greet(_context: &Context) {} }
            pub struct Named;
            #[cgp_impl(Named: crate::shop::GreeterComponent)]
            impl Greeter { fn greet(&self) {} }
            pub struct ByHand;
            impl<Context> Greeter<Context> for ByHand { fn greet(_context: &Context) {} }
            impl CanGreet for u8 { fn greet(&self) {} }
            #[cgp_component(Waver)]
            pub trait CanWave { fn wave(&self); }
            #[cgp_impl(InAttribute)]
            impl Waver { fn wave(&self) {} }
        }",
        |cx, source| {
            let path_of = |key: DefId| cx.tcx.def_path_str(key);
            for (place, name, expected) in [
                (
                    "(InAttribute)]\n            impl Greeter",
                    11,
                    "here::GreeterComponent",
                ),
                ("InImpl {", 6, "here::GreeterComponent"),
                ("Named: ", 5, "shop::GreeterComponent"),
                (
                    "(InAttribute)]\n            impl Waver",
                    11,
                    "here::WaverComponent",
                ),
            ] {
                let whole = last_place_of(cx.tcx, source, place);
                let start = whole.lo() + BytePos(u32::from(place.starts_with('(')));
                let provider = whole.with_lo(start).with_hi(start + BytePos(name));
                let header = cx.header_of_provider_at(provider).expect(place);
                let key = cx.marked_key(header.impl_did).expect(place);
                assert_eq!(path_of(key), expected, "`{place}`");
            }
            let by_hand = impl_of(cx, "Greeter", "ByHand");
            assert_eq!(cx.marked_key(by_hand), None);
            let consumer = last_place_of(cx.tcx, source, "u8 { fn greet");
            let consumer = consumer.with_hi(consumer.lo() + BytePos(2));
            assert!(cx.header_of_provider_at(consumer).is_none());
        },
    );
}

// Property: of the headers that several calls of one macro write at one place, the one of the call
//   that the place comes from is found, by its trait and by its provider, and its key is the one
//   that its own macro marked.
// Concern: an error on the header of the second call was read as a repeat of the first one's, which
//   lost it.
// Handled: an impl of the place's own call comes before one of another call.
#[test]
fn a_header_is_of_the_macro_call_of_its_place() {
    with_names(
        "pub mod here {
            use cgp::prelude::*;
            #[cgp_component(First)]
            pub trait CanFirst { fn act(&self); }
            #[cgp_component(Second)]
            pub trait CanSecond { fn act(&self); }
            pub struct Fixed<T>(pub T);
            pub struct Twice<T>(pub T);
            macro_rules! provide { ($provider_trait:ident, $value:ty) => {
                #[cgp_provider]
                impl<Context> $provider_trait<Context> for Fixed<$value> {
                    fn act(_context: &Context) {}
                }
            } }
            provide!(First, u8);
            provide!(Second, u16);
            macro_rules! first_for { ($value:ty) => {
                #[cgp_provider]
                impl<Context> First<Context> for Twice<$value> { fn act(_context: &Context) {} }
            } }
            first_for!(u32);
            first_for!(u64);
        }",
        |cx, _| {
            let provider_of = |did| impl_self_ty_span(cx.tcx, did).expect("the impl is local");
            for (name, key) in [
                ("First", "here::FirstComponent"),
                ("Second", "here::SecondComponent"),
            ] {
                let impl_did = impl_of(cx, name, "Fixed<$value>");
                let header = cx.header_of_provider_at(provider_of(impl_did));
                assert_eq!(header.expect(name).impl_did, impl_did);
                let marked = cx.marked_key(impl_did).expect(name);
                assert_eq!(cx.tcx.def_path_str(marked), key);
            }
            let impls = impls_of(cx, "First", "Twice<$value>");
            assert_eq!(impls.len(), 2);
            for impl_did in impls {
                let of_trait = cx
                    .tcx
                    .hir_expect_item(impl_did.expect_local())
                    .expect_impl()
                    .of_trait;
                let path = of_trait.expect("the impl is of a trait").trait_ref.path;
                let name = path.segments.last().expect("a name").ident.span;
                let header = cx.provider_header_at(name).expect("its header");
                assert_eq!(header.impl_did, impl_did);
            }
        },
    );
}

// Property: the components are listed with their keys and provider traits, those of a dependency
//   included, and a key leads to its consumer trait.
#[test]
fn a_component_is_read_by_its_key() {
    with_names("pub struct Text;", |cx, _| {
        let components = cx.components();
        let named = |marker: &str| {
            components
                .iter()
                .find(|component| cx.item_name(component.marker) == marker)
                .map(|component| cx.item_name(component.provider_trait))
        };
        assert_eq!(named("GreeterComponent").as_deref(), Some("Greeter"));
        assert_eq!(named("ReaderComponent").as_deref(), Some("Reader"));
        assert_eq!(
            named("ErrorTypeProviderComponent").as_deref(),
            Some("ErrorTypeProvider")
        );
        assert_eq!(named("Text"), None);

        for (item, consumer) in [
            ("shop::GreeterComponent", Some("CanGreet")),
            ("shop::ReaderComponent", Some("CanRead")),
            ("shop::GreetHello", None),
            ("Text", None),
        ] {
            let found = cx.consumer_trait_keyed_by(definition_of(cx.tcx, item));
            let found = found.map(|consumer| cx.item_name(consumer));
            assert_eq!(found.as_deref(), consumer, "`{item}`");
        }
    });
}

// Property: a consumer trait is found by its name wherever it is, and a trait of another kind with
//   the name is not one.
#[test]
fn consumer_traits_are_found_by_their_name() {
    let other = "pub mod mall {
        use cgp::prelude::*;
        #[cgp_component(Waver)]
        pub trait CanGreet { fn wave(&self); }
        pub trait CanRead {}
    }";
    with_names(other, |cx, _| {
        assert_eq!(cx.consumer_traits_named("CanGreet").len(), 2);
        assert_eq!(cx.consumer_traits_named("CanRead").len(), 1);
        assert_eq!(cx.consumer_traits_named("Greeter").len(), 0);
        assert_eq!(cx.consumer_traits_named("HasErrorType").len(), 1);
    });
}

// Property: a type of the crate counts in any module, and one of a dependency when it is public
//   there. A trait, a function, and a type parameter are no types of the name.
#[test]
fn a_type_is_declared_where_the_crate_could_import_it() {
    let items = "mod hidden { pub type Alias = u8; enum Choice {} pub fn Helper() {} }
        pub fn generic<Param>() {}";
    with_names(items, |cx, _| {
        for name in ["GreetHello", "Alias", "Choice", "UseType", "HashMap"] {
            assert!(cx.is_type_declared(name), "`{name}`");
        }
        for name in ["CanGreet", "Helper", "Param", "Nowhere"] {
            assert!(!cx.is_type_declared(name), "`{name}`");
        }
    });
}

// Property: the providers of a component are the types with an impl of its provider trait, and no
//   blanket impl is one.
#[test]
fn the_providers_of_a_component_are_listed() {
    let items = "use cgp::prelude::*;
        use shop::{Greeter, GreeterComponent};
        #[cgp_impl(new GreetLoudly<T>)]
        impl<T> Greeter { fn greet(&self) {} }
        #[cgp_provider]
        impl<Context> Greeter<Context> for (u8, u8) { fn greet(_context: &Context) {} }";
    with_names(items, |cx, _| {
        let names = cx.provider_names(definition_of(cx.tcx, "shop::Greeter"));
        for name in ["GreetHello", "GreetLoudly"] {
            assert!(names.iter().any(|known| known == name), "{names:?}");
        }
        assert!(!names.iter().any(|known| known == "Reader"), "{names:?}");
        let impls = cx
            .tcx
            .trait_impls_of(definition_of(cx.tcx, "shop::Greeter"));
        let listed = impls.non_blanket_impls().values().flatten().count();
        assert_eq!(listed - names.len(), 1, "the tuple alone has no name");
    });
}

// Property: the parts of a requirement read as in a message, the context with its parameters.
#[test]
fn a_requirement_prints_as_in_a_message() {
    let items = "use cgp::prelude::*;
        use shop::{GreeterComponent, GreetHello};
        pub struct App<'a, T>(pub &'a T);
        delegate_components! { <'a, T> App<'a, T> { GreeterComponent: GreetHello } }";
    with_names(items, |cx, _| {
        let entry = impl_of(cx, "DelegateComponent", "App<'a, T>");
        assert_eq!(cx.print_self_type(entry), "App<'a, T>");
        assert!(
            cx.print_item(definition_of(cx.tcx, "shop::CanGreet"))
                .ends_with("CanGreet")
        );
    });
}

// Property: the parameters of a definition are listed in its order, of every kind, without the
//   `Self` of a trait.
#[test]
fn the_parameters_of_a_definition_are_listed() {
    let items = "pub struct Grid<'a, T, const N: usize>(pub &'a [T; N]);";
    with_names(items, |cx, _| {
        assert_eq!(
            cx.param_names(definition_of(cx.tcx, "Grid")),
            ["'a", "T", "N"]
        );
        let names = |path| cx.param_names(definition_of(cx.tcx, path));
        assert_eq!(names("shop::ReaderComponent"), ["'a", "T"]);
        assert_eq!(names("shop::GreeterComponent").len(), 0);
        let of_trait = names("shop::Reader");
        assert_eq!(of_trait.len(), 3, "{of_trait:?}");
        assert_eq!((&*of_trait[0], &*of_trait[2]), ("'a", "T"));
    });
}

// Property: a module has in scope what it declares, and what its `use` items import by name, in a
//   list, or by a glob of a module that declares or re-exports the item. An item that an import or
//   a re-export renames is not in scope. Only a `use` that names the item is an import by name.
#[test]
fn a_module_has_its_items_and_its_imports_in_scope() {
    for (import, by_name, in_scope) in [
        ("", false, false),
        ("use crate::shop::GreeterComponent;", true, true),
        ("use crate::shop::{CanGreet, GreeterComponent};", true, true),
        ("use crate::shop::GreeterComponent as Key;", false, false),
        ("use crate::shop::GreeterComponent as _;", false, false),
        (
            "use crate::shop::{GreeterComponent as Key, GreeterComponent};",
            true,
            true,
        ),
        ("use crate::shop::*;", false, true),
        ("use crate::facade::*;", false, true),
        ("use crate::renaming::*;", false, false),
        ("use crate::shop::{CanGreet, self};", false, false),
        ("use cgp::prelude::*;", false, false),
    ] {
        let items = format!(
            "pub mod facade {{ pub use crate::shop::GreeterComponent; }}
            pub mod renaming {{ pub use crate::shop::GreeterComponent as Key; }}
            pub mod user {{ {import} pub struct Owner; }}"
        );
        with_names(&items, |cx, _| {
            let marker = definition_of(cx.tcx, "shop::GreeterComponent");
            let owner = definition_of(cx.tcx, "user::Owner");
            assert_eq!(cx.is_imported_by_name(marker, owner), by_name, "{import}");
            assert_eq!(cx.is_in_scope(marker, owner), in_scope, "{import}");
        });
    }
    with_names("", |cx, _| {
        let marker = definition_of(cx.tcx, "shop::GreeterComponent");
        let neighbor = definition_of(cx.tcx, "shop::GreetHello");
        assert!(cx.is_in_scope(marker, neighbor), "its own module");
        assert!(!cx.is_imported_by_name(marker, neighbor));
    });
}

// Property: a `use` line goes before the first `use` that the program wrote without an attribute,
//   or else before the first item, at the start of the line with its indentation. Behind other code
//   it goes at the item.
#[test]
fn a_use_line_goes_before_the_first_use_or_item() {
    for (body, before, indent, before_use) in [
        (
            "\n    pub struct Owner;\n    use std::fmt;\n",
            "    use std::fmt;",
            "    ",
            true,
        ),
        (
            "\n    #[allow(unused)]\n    use std::fmt;\n    use std::io;\n    pub struct Owner;\n",
            "    use std::io;",
            "    ",
            true,
        ),
        (
            "\n    generate! {}\n    use std::io;\n    pub struct Owner;\n",
            "    use std::io;",
            "    ",
            true,
        ),
        (
            "\n  pub struct Owner;\n",
            "  pub struct Owner;",
            "  ",
            false,
        ),
        (" pub struct Owner; ", "pub struct Owner;", "", false),
    ] {
        let generate = "macro_rules! generate { () => { use std::fmt; } }";
        with_names(
            &format!("{generate}\npub mod user {{{body}}}"),
            |cx, source| {
                let owner = definition_of(cx.tcx, "user::Owner");
                let found = cx.use_place(owner).expect("the module has a place");
                let expected = last_place_of(cx.tcx, source, before).shrink_to_lo();
                assert_eq!(found.span.lo(), expected.lo(), "{body}");
                assert!(found.span.is_empty(), "{body}");
                assert_eq!((&*found.indent, found.before_use), (indent, before_use));
            },
        );
    }
}

// Property: a module that a macro wrote has no place for a `use` line, and no place of a macro can
//   be edited.
#[test]
fn what_a_macro_wrote_is_not_edited() {
    let items = "macro_rules! generate { () => { pub mod user { pub struct Owner; } } }
        generate! {}
        pub struct Plain;";
    with_names(items, |cx, source| {
        let owner = definition_of(cx.tcx, "user::Owner");
        assert!(cx.use_place(owner).is_none());
        let generated = cx.tcx.def_span(owner);
        let plain = last_place_of(cx.tcx, source, "Plain");
        assert!(cx.can_offer_fix(plain) && !cx.can_offer_fix(generated));
        assert!(cx.can_edit_with(plain, plain));
        assert!(!cx.can_edit_with(generated, plain));
    });
}

// Property: the source of an attribute is the file up to the provider that it holds, or up to the
//   impl, and each place is where the text of the attribute's naming goes.
#[test]
fn the_source_of_an_attribute_ends_at_its_provider_or_its_impl() {
    let items = "use cgp::prelude::*;
        use shop::{Greeter, GreeterComponent};
        pub struct Held;
        #[cgp_impl(Held)]
        impl Greeter { fn greet(&self) {} }
        pub struct Named;
        #[cgp_provider]
        impl<Context> Greeter<Context> for Named { fn greet(_context: &Context) {} }";
    with_names(items, |cx, source| {
        let held = impl_of(cx, "Greeter", "Held");
        let Some(AttributeSource::HoldsProvider { before, provider }) = cx.attribute_source(held)
        else {
            panic!("the attribute holds the provider");
        };
        assert_eq!(provider, "Held");
        assert!(before.ends_with("#[cgp_impl("), "{before}");
        let after = cx.attribute_place(held, AttributePlace::AfterProvider);
        let expected = last_place_of(cx.tcx, source, "Held)]").lo() + BytePos(4);
        assert_eq!(
            after.map(|span| (span.lo(), span.hi())),
            Some((expected, expected))
        );

        let named = impl_of(cx, "Greeter", "Named");
        let Some(AttributeSource::AboveImpl { before }) = cx.attribute_source(named) else {
            panic!("the impl names its provider");
        };
        assert!(before.trim_end().ends_with("#[cgp_provider]"), "{before}");
        let end = before.len() - before.rfind("]").expect("the attribute closes");
        let back = u32::try_from(end).expect("a short distance");
        let found = cx.attribute_place(named, AttributePlace::BeforeImpl(back));
        let expected = last_place_of(cx.tcx, source, "]\n        impl<Context>").lo();
        assert_eq!(
            found.map(|span| (span.lo(), span.hi())),
            Some((expected, expected))
        );

        // An impl of another crate has neither.
        let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, "HasErrorType"));
        let foreign = impls.find(|impl_did| !impl_did.is_local());
        let foreign = foreign.expect("`cgp` implements the trait");
        assert_eq!(cx.attribute_source(foreign), None);
        for place in [AttributePlace::AfterProvider, AttributePlace::BeforeImpl(1)] {
            assert!(cx.attribute_place(foreign, place).is_none(), "{place:?}");
        }
    });
}

// Property: in a macro of the program, the attribute holds the provider when the macro writes both.
//   When the call gives the provider or the trait, the source up to the impl is given, whose last
//   attribute is the one in the macro.
// Concern: an argument of the call stands after the macro, or before it in another file, so its
//   place does not tell what holds it.
// Handled: the provider counts as in the attribute only where one text holds it and the impl.
#[test]
fn an_attribute_in_a_macro_is_told_by_the_impl_beside_it() {
    let items = "
        use cgp::prelude::*;
        use shop::{Greeter, GreeterComponent};
        pub struct Written;
        pub struct Fixed<T>(pub T);
        macro_rules! both { ($name:ident) => {
            #[cgp_impl(Written)]
            impl Greeter { fn $name(&self) {} }
        } }
        both!(greet);
        macro_rules! by_impl { ($provider:ident) => {
            #[cgp_impl(new $provider)]
            impl Greeter { fn greet(&self) {} }
        } }
        by_impl!(Given);
        macro_rules! by_trait { ($provider_trait:ident) => {
            #[cgp_provider]
            impl<Context> $provider_trait<Context> for Fixed<u8> { fn greet(_context: &Context) {} }
        } }
        by_trait!(Greeter);";
    with_names(items, |cx, _| {
        let source_of = |provider| {
            cx.attribute_source(impl_of(cx, "Greeter", provider))
                .expect(provider)
        };
        let AttributeSource::HoldsProvider { before, provider } = source_of("Written") else {
            panic!("the attribute in the macro holds the provider");
        };
        assert!(before.ends_with("#[cgp_impl(") && provider == "Written");
        for (provider, attribute) in [
            ("Given", "#[cgp_impl(new $provider)]"),
            ("Fixed<u8>", "#[cgp_provider]"),
        ] {
            let AttributeSource::AboveImpl { before } = source_of(provider) else {
                panic!("the attribute stands above the impl of `{provider}`");
            };
            assert!(before.trim_end().ends_with(attribute), "{before}");
        }
    });
}

// Property: a header is found by its trait's path without the arguments, from the first segment to
//   the name, and by no shorter or longer place. Its key and its arguments are read though the key
//   leaves out its lifetimes, and a lifetime that the header leaves out has no text.
// Concern: the types of the `IsProviderFor` impl would report the key without its other arguments,
//   while the pass over the resolver's errors runs.
// Handled: the key is read from its path.
#[test]
fn a_header_is_found_by_the_path_of_its_trait() {
    with_names(
        "pub struct ReadAll;
        #[cgp::prelude::cgp_provider]
        impl<'a, Context> crate::shop::Reader<'a, Context, u8> for ReadAll {
            fn read(_context: &Context, _from: &'a u8) {}
        }
        pub struct ReadAny;
        #[cgp::prelude::cgp_provider]
        impl<Context> shop::Reader<Context, u16> for ReadAny {
            fn read(_context: &Context, _from: &u16) {}
        }",
        |cx, source| {
            for (path, provider, args) in [
                (
                    "crate::shop::Reader",
                    "ReadAll",
                    [Some("'a"), Some("Context"), Some("u8")],
                ),
                (
                    "shop::Reader<Context, u16",
                    "ReadAny",
                    [None, Some("Context"), Some("u16")],
                ),
            ] {
                let place = last_place_of(cx.tcx, source, path);
                let len = path.split('<').next().expect("a path").len();
                let len = BytePos(u32::try_from(len).expect("a short path"));
                let whole = place.with_hi(place.lo() + len);
                let header = cx.header_of_path_at(whole).expect(path);
                assert_eq!(header.impl_did, impl_of(cx, "Reader", provider));
                let written: Vec<_> = header.args.iter().map(Option::as_deref).collect();
                assert_eq!(written, args, "`{path}`");
                let key = cx.marked_key(header.impl_did).expect(path);
                assert_eq!(cx.tcx.def_path_str(key), "shop::ReaderComponent");
                let name = whole.with_lo(whole.hi() - BytePos(6));
                assert!(cx.header_of_path_at(name).is_none(), "the name alone");
                let longer = whole.with_hi(whole.hi() + BytePos(4));
                assert!(cx.header_of_path_at(longer).is_none(), "with an argument");
            }
        },
    );
}
