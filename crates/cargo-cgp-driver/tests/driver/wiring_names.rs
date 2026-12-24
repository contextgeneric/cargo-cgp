//! The questions on a wiring name that does not resolve, answered by the compiler's context.
//!
//! The harness stops after name resolution here, as the tool's own pass over these names runs then,
//! so a source can hold a name that nothing declares.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::ResolveCache;
use cargo_cgp_facts::{CanNameItem as _, CanReadSourceText as _};
use cargo_cgp_rustc_testing::with_expanded_tcx;
use cargo_cgp_wiring_names::{
    AttributePlace, AttributeSource, CanCountImportPaths as _, CanFindKeyedConsumer as _,
    CanFindNamedDefinitions as _, CanFindProviderHeader as _, CanFindUsePlace as _,
    CanListComponents as _, CanListNameSlots as _, CanListParamNames as _,
    CanListProviderNames as _, CanPrintRequirement as _, CanReadAttribute as _, CanReadScope as _,
    CanRecognizeEditablePlace as _, NameSlot,
};
use rustc_span::def_id::DefId;
use rustc_span::{BytePos, Span};

use crate::driver::subject::trait_named;

/// A module with a component, a provider of it, and a component with parameters.
const SHOP: &str = "pub mod shop {
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct GreetHello;
    #[cgp_impl(GreetHello)]
    impl Greeter { fn greet(&self) {} }
    #[cgp_component { name: ReaderComponent<'a, T>, provider: Reader }]
    pub trait CanRead<'a, T> { fn read(&self, from: &'a T); }
}
";

/// Resolve the names of `items`, after [`SHOP`], and run `check` with the compiler's context and
/// the whole source.
pub fn with_names(items: &str, check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, &str) + Send) {
    let source = format!("{SHOP}{items}\n");
    with_expanded_tcx(&source, |tcx| {
        let cache = ResolveCache::default();
        check(RustcCx { tcx, cache: &cache }, &source);
    });
}

/// The place of the last `text` in `source`.
pub fn place(cx: RustcCx<'_, '_>, source: &str, text: &str) -> Span {
    let at = source.rfind(text).expect("the source holds the text");
    let start = cx.tcx.hir_root_module().spans.inner_span.lo();
    let offset = |bytes: usize| start + BytePos(u32::try_from(bytes).expect("a short source"));
    let span = Span::with_root_ctxt(offset(at), offset(at + text.len()));
    assert_eq!(cx.source_text(span).as_deref(), Some(text));
    span
}

/// The one definition of the program whose path is `path`.
pub fn definition(cx: RustcCx<'_, '_>, path: &str) -> DefId {
    let mut found = cx.tcx.hir_crate_items(()).definitions().filter(|&local| {
        cx.tcx.opt_item_name(local.to_def_id()).is_some()
            && cx
                .tcx
                .def_path(local.to_def_id())
                .to_string_no_crate_verbose()
                == format!("::{path}")
    });
    let item = found
        .next()
        .unwrap_or_else(|| panic!("no item is `{path}`"));
    item.to_def_id()
}

/// The first impl of `trait_name` in the program for a type whose text is `for_type`.
fn impl_of(cx: RustcCx<'_, '_>, trait_name: &str, for_type: &str) -> DefId {
    let mut impls = cx.tcx.hir_crate_items(()).definitions().filter(|&local| {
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
    impls.next().expect("the program has the impl").to_def_id()
}

/// What a place in the wiring is, with the key's text, the definition that the key names, and, for
/// a type in a path, whether it is in the value and whether it is a whole segment.
fn read_slots(cx: RustcCx<'_, '_>, source: &str, text: &str) -> Vec<String> {
    let name = |item: Option<DefId>| item.map(|item| cx.item_name(item));
    let slots = cx.name_slots_at(place(cx, source, text));
    let read = slots.into_iter().map(|slot| match slot {
        NameSlot::<RustcCx<'_, '_>>::Key { key, .. } => {
            format!("key {:?} trait {:?}", name(key.item), name(key.trait_did))
        }
        NameSlot::<RustcCx<'_, '_>>::Value { key, .. } => {
            let text = cx.source_text(key.span).expect("the key's source");
            format!("value of `{text}` {:?}", name(key.item))
        }
        NameSlot::<RustcCx<'_, '_>>::CgpImplProvider => "provider".to_owned(),
        NameSlot::<RustcCx<'_, '_>>::Inside {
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

// Property: a key and a value are found by their place, resolved or not, with what the key names. A
//   type in a provider's own arguments has no place.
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
        } }",
        &[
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
            let slots = cx.name_slots_at(place(cx, source, value));
            let [NameSlot::<RustcCx<'_, '_>>::Value { key, .. }] = slots[..] else {
                panic!("`{value}` is the value of one entry");
            };
            let item = key.item.map(|item| cx.item_name(item));
            assert_eq!(item.as_deref(), expected, "`{value}`");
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
            let whole = place(cx, source, "Reading<'b");
            let name = whole.with_hi(whole.lo() + BytePos(7));
            let header = cx.provider_header_at(name).expect("a header is there");
            assert_eq!(header.written, "Reading");
            let args: Vec<_> = header.args.iter().map(Option::as_deref).collect();
            assert_eq!(args.len(), 3, "{args:?}");
            assert_eq!((args[0], args[2]), (Some("'b"), Some("Vec<u8>")));
            assert_eq!(cx.item_name(header.provider_trait), "Reader");
            assert_eq!(cx.item_name(header.marker), "ReaderComponent");
            assert!(cx.provider_header_at(whole).is_none(), "a longer place");
            let trait_name = place(cx, source, "CanGreet for")
                .with_hi(place(cx, source, "CanGreet for").lo() + BytePos(8));
            assert!(cx.provider_header_at(trait_name).is_none(), "a consumer");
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
            let found = cx.consumer_trait_keyed_by(definition(cx, item));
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
        let names = cx.provider_names(definition(cx, "shop::Greeter"));
        for name in ["GreetHello", "GreetLoudly"] {
            assert!(names.iter().any(|known| known == name), "{names:?}");
        }
        assert!(!names.iter().any(|known| known == "Reader"), "{names:?}");
        let impls = cx.tcx.trait_impls_of(definition(cx, "shop::Greeter"));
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
            cx.print_item(definition(cx, "shop::CanGreet"))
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
        assert_eq!(cx.param_names(definition(cx, "Grid")), ["'a", "T", "N"]);
        let names = |path| cx.param_names(definition(cx, path));
        assert_eq!(names("shop::ReaderComponent"), ["'a", "T"]);
        assert_eq!(names("shop::GreeterComponent").len(), 0);
        let of_trait = names("shop::Reader");
        assert_eq!(of_trait.len(), 3, "{of_trait:?}");
        assert_eq!((&*of_trait[0], &*of_trait[2]), ("'a", "T"));
    });
}

// Property: a module has in scope what it declares, and what its `use` items import by name, in a
//   list, under another name, or by a glob of a module that declares or re-exports the item. Only
//   a `use` that names the item is an import by name.
#[test]
fn a_module_has_its_items_and_its_imports_in_scope() {
    for (import, by_name, in_scope) in [
        ("", false, false),
        ("use crate::shop::GreeterComponent;", true, true),
        ("use crate::shop::{CanGreet, GreeterComponent};", true, true),
        ("use crate::shop::GreeterComponent as Key;", true, true),
        ("use crate::shop::*;", false, true),
        ("use crate::facade::*;", false, true),
        ("use crate::shop::{CanGreet, self};", false, false),
        ("use cgp::prelude::*;", false, false),
    ] {
        let items = format!(
            "pub mod facade {{ pub use crate::shop::GreeterComponent; }}
            pub mod user {{ {import} pub struct Owner; }}"
        );
        with_names(&items, |cx, _| {
            let marker = definition(cx, "shop::GreeterComponent");
            let owner = definition(cx, "user::Owner");
            assert_eq!(cx.is_imported_by_name(marker, owner), by_name, "{import}");
            assert_eq!(cx.is_in_scope(marker, owner), in_scope, "{import}");
        });
    }
    with_names("", |cx, _| {
        let marker = definition(cx, "shop::GreeterComponent");
        let neighbor = definition(cx, "shop::GreetHello");
        assert!(cx.is_in_scope(marker, neighbor), "its own module");
        assert!(!cx.is_imported_by_name(marker, neighbor));
    });
}

// Property: a second path to an item counts only where the module can see it.
#[test]
fn an_item_has_one_import_path_or_more() {
    for (facade, expected) in [
        ("", true),
        (
            "pub mod facade { pub use crate::shop::GreeterComponent; }",
            false,
        ),
        (
            "pub mod facade { use crate::shop::GreeterComponent; }",
            true,
        ),
    ] {
        with_names(&format!("{facade} pub struct Owner;"), |cx, _| {
            let marker = definition(cx, "shop::GreeterComponent");
            let owner = definition(cx, "Owner");
            assert_eq!(cx.has_one_import_path(marker, owner), expected, "{facade}");
        });
    }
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
                let owner = definition(cx, "user::Owner");
                let found = cx.use_place(owner).expect("the module has a place");
                let expected = place(cx, source, before).shrink_to_lo();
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
        let owner = definition(cx, "user::Owner");
        assert!(cx.use_place(owner).is_none());
        let generated = cx.tcx.def_span(owner);
        let plain = place(cx, source, "Plain");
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
        let expected = place(cx, source, "Held)]").lo() + BytePos(4);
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
        let expected = place(cx, source, "]\n        impl<Context>").lo();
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
