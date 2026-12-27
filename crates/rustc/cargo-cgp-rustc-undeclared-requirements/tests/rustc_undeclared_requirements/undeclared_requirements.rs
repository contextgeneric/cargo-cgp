//! The questions on a definition, on what a component requires, and on the types that a trait
//! declares, answered by the compiler's context.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{CanNameItem as _, CanReadByteRange, CanReadImplHeader as _};
use cargo_cgp_rustc_testing::{definition_of, last_place_of};
use cargo_cgp_undeclared_requirements::{
    CanCheckBoundDeclaration as _, CanListAssociatedTypes as _, CanListBareTypes as _,
    CanListBlanketImpls as _, CanListContextParamImpls as _, CanListItemsAround as _,
    CanListNamedItems as _, CanListTraitRequirements as _, CanPrintContextBound as _,
    CanPrintErrorBounds as _, CanReadPathTrait as _, CanReadPrecedingText as _,
    CanSearchTraits as _, ItemAround,
};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::Ty;
use rustc_span::{BytePos, Pos as _};

use crate::rustc_undeclared_requirements::support::{
    ReaderCx, trait_named, with_items, with_unresolved_items,
};

/// The impl of the trait named `trait_name` in the program for a type whose text is `for_type`.
fn impl_of(cx: ReaderCx<'_>, trait_name: &str, for_type: &str) -> DefId {
    let mut impls = cx.tcx.all_impls(trait_named(cx.tcx, trait_name));
    let found = impls.find(|&impl_did| {
        impl_did.is_local() && cx.tcx.type_of(impl_did).skip_binder().to_string() == for_type
    });
    found.unwrap_or_else(|| panic!("no impl of `{trait_name}` is for `{for_type}`"))
}

/// What the trait of the impl `impl_did` requires of `bounded`, each bound as a provider writes it.
fn bounds_on<'tcx>(cx: ReaderCx<'tcx>, impl_did: DefId, bounded: Ty<'tcx>) -> Vec<String> {
    let context = cx.impl_header(impl_did).first_argument.expect("a context");
    let requirements = cx.trait_requirements(impl_did).into_iter();
    let on_type = requirements.filter(|found| found.bounded == bounded);
    let printed = on_type.map(|found| {
        let bound = cx.print_context_bound(found.obligation, context, None);
        let own = cx.item_name(found.trait_did);
        assert!(bound.contains(&own));
        let renamed = cx.print_context_bound(found.obligation, context, Some("Renamed"));
        assert_eq!(renamed, bound.replacen(&own, "Renamed", 1));
        bound
    });
    printed.collect()
}

/// The bytes of the last `text` in `source`.
fn bytes(cx: ReaderCx<'_>, source: &str, text: &str) -> ByteRange {
    <ReaderCx<'_> as CanReadByteRange>::byte_range(last_place_of(cx.tcx, source, text))
}

// Property: the postcondition of `context_param_impls`: an impl counts by its parameter, whoever
//   wrote it, and has the place of itself, of its macro's call, and of each method's body.
#[test]
fn an_impl_with_the_context_parameter_has_its_places() {
    let items = "
        pub trait Plain { const SIZE: usize; fn first(&self) {} fn second(&self) {} }
        pub fn hold() { impl<__Context__> Plain for [__Context__; 2] { const SIZE: usize = 2; } }
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); fn wave(&self) {} }

        #[cgp_impl(new GreetHello)]
        impl Greeter { fn greet(&self) { let _hello = 1; } }
        #[cgp_impl(new GreetNamed)]
        impl<Context> Greeter for Context { fn greet(&self) {} }

        impl<__Context__: Clone> Plain for (__Context__,) {
            const SIZE: usize = { 7 };
            fn first(&self) { let _first = 1; }
        }
        impl<Context> Plain for [Context; 1] { const SIZE: usize = 1; }
        pub struct Bag;
        impl Bag { pub fn own<__Context__>(&self) {} }
    ";
    with_items(items, |cx, source| {
        let impls = cx.context_param_impls();
        let found = |impl_did| impls.iter().find(|found| found.impl_did == impl_did);

        let provider = found(impl_of(cx, "Greeter", "GreetHello")).expect("a macro's impl");
        let written = "impl Greeter { fn greet(&self) { let _hello = 1; } }";
        assert!(provider.range.contains(bytes(cx, source, written)));
        assert_eq!(
            provider.context_param,
            bytes(cx, source, "#[cgp_impl(new GreetHello)]")
        );
        assert_eq!(
            provider.method_bodies,
            [bytes(cx, source, "{ let _hello = 1; }")]
        );

        let by_hand = found(impl_of(cx, "Plain", "(__Context__,)")).expect("an impl by hand");
        let parameter = bytes(cx, source, "__Context__: Clone");
        assert!(parameter.contains(by_hand.context_param));
        let body = bytes(cx, source, "{ let _first = 1; }");
        assert_eq!(by_hand.method_bodies, [body], "a constant is no method");

        for other in [
            impl_of(cx, "Greeter", "GreetNamed"),
            impl_of(cx, "Plain", "[Context; 1]"),
        ] {
            assert_eq!(found(other), None, "the context has another name");
        }
        let nested =
            found(impl_of(cx, "Plain", "[__Context__; 2]")).expect("an impl in a function");
        let places = [nested, provider, by_hand].map(|one| {
            let mut listed = impls.iter();
            listed.position(|found| found == one).expect("listed")
        });
        assert!(places.is_sorted(), "{places:?}");
    });
}

// Property: the postcondition of `trait_requirements`, and a bound prints with the context as
//   `Self`, by its own names, and without a last argument that equals its default.
#[test]
fn a_trait_requires_its_bounds_of_an_impl() {
    let items = "
        pub mod tags { pub struct Red; }
        pub trait HasName {}
        pub trait TagFor<Tag, Mark: ?Sized = Tag> {}
        #[cgp_type]
        pub trait HasUnitType { type Unit; }

        #[cgp_component(Greeter)]
        #[extend(HasName, HasUnitType<Unit = u8>, TagFor<tags::Red>)]
        pub trait CanGreet<Item> where Item: Copy, Self: TagFor<u8, Self> + TagFor<Item, u8> {
            fn greet(&self, item: Item);
        }

        #[cgp_impl(new GreetHello)]
        #[uses(HasName, HasUnitType<Unit = u8>, TagFor<tags::Red>, TagFor<u8, Self>)]
        #[uses(TagFor<Vec<T>, u8>)]
        impl<T> Greeter<Vec<T>> where Vec<T>: Copy { fn greet(&self, _item: Vec<T>) {} }
    ";
    with_items(items, |cx, _| {
        let impl_did = impl_of(cx, "Greeter", "GreetHello");
        let context = cx.impl_header(impl_did).first_argument.expect("a context");
        assert_eq!(
            bounds_on(cx, impl_did, context),
            [
                "Sized",
                "TagFor<u8, Self>",
                "TagFor<Vec<T>, u8>",
                "HasName",
                "HasUnitType",
                "TagFor<Red>",
            ]
        );
        let provider = cx.impl_header(impl_did).self_type;
        assert_eq!(
            bounds_on(cx, impl_did, provider),
            [
                "MetaSized",
                "IsProviderFor<GreeterComponent, Self, Vec<T>>",
                "Greeter<Self, Vec<T>>",
            ]
        );
    });
}

// Property: a bound is written with each lifetime that a declaration of it needs: the text that the
//   provider here declares is the text that is printed.
// Concern: the compiler's trimmed printing leaves out the lifetime of a reference and of a trait
//   object, and `#[uses(TagFor<&K>)]` does not compile.
// Handled: the lifetimes that the trimmed printing leaves out are written before it runs.
#[test]
fn a_bound_has_the_lifetimes_that_its_declaration_needs() {
    let bounds = [
        "TagFor<&'a K>",
        "TagFor<&'a mut Vec<&'b K>>",
        "TagFor<(&'static str, Name<'b>)>",
        "TagFor<Box<(dyn Local + 'a)>>",
        "TagFor<&'a (dyn Local + 'static)>",
        "TagFor<&'a (dyn Local + 'b)>",
        "TagFor<dyn Local>",
        "TagFor<&'static dyn Local>",
        "TagFor<fn(&u8) -> &u8>",
        "TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>",
        "TagFor<&'a for<'x> fn(Name<'x>, &'a u8) -> Name<'x>>",
        "TagFor<dyn Fn(&u8)>",
        "for<'x> TagFor<&'x str>",
        "for<'x, 'y> CanPair<'x, 'y, &'x Self>",
        "for<'x> TagFor<for<'y> fn(&'x u8, &'y u8) -> &'y u8>",
    ];
    // Two bounds of one component that differ in a lifetime alone would be ambiguous.
    let components = bounds.iter().enumerate().map(|(at, bound)| {
        format!(
            "
            #[cgp_component(Greeter{at})]
            #[extend({bound})]
            pub trait CanGreet{at}<'a, 'b: 'a, K: 'static> {{ fn greet(&self, k: &'a K, l: &'b K); }}
            #[cgp_impl(new GreetHello{at})]
            #[uses({bound})]
            impl<'a, 'b: 'a, K: 'static> Greeter{at}<'a, 'b, K> {{
                fn greet(&self, _k: &'a K, _l: &'b K) {{}}
            }}
            "
        )
    });
    let components: String = components.collect();
    let items = format!(
        "
        pub struct Name<'n>(pub &'n str);
        pub trait Local {{}}
        pub trait TagFor<T: ?Sized> {{}}
        pub trait CanPair<'l, 'm, T: ?Sized> {{}}
        {components}
        "
    );
    with_items(&items, |cx, _| {
        for (at, bound) in bounds.iter().enumerate() {
            let impl_did = impl_of(cx, &format!("Greeter{at}"), &format!("GreetHello{at}"));
            let context = cx.impl_header(impl_did).first_argument.expect("a context");
            assert_eq!(bounds_on(cx, impl_did, context), ["Sized", bound]);
        }
    });
}

// Property: the postcondition of `is_declarable`. Each bound that no attribute can hold stands
//   beside one of its shape that an attribute can.
#[test]
fn an_attribute_can_hold_a_bound_with_named_lifetimes() {
    // The generics of the provider's impl, the arguments of its trait, the bound of the component,
    // which calls its lifetime `'a`, and the answer.
    let cases = [
        ("", "'_, K", "HasName", true),
        ("", "'_, K", "TagFor<&'a K>", false),
        ("'c, ", "'c, K", "TagFor<&'a K>", true),
        ("", "'_, K", "TagFor<Name<'a>>", false),
        ("", "'_, K", "TagFor<&'static K>", true),
        ("", "'_, K", "TagFor<Box<dyn Local>>", true),
        ("", "'_, K", "TagFor<Box<dyn Local + 'a>>", false),
        ("", "'_, K", "TagFor<fn(&u8) -> &u8>", true),
        ("", "'_, K", "Fn(&u8) -> u8", false),
        ("", "'_, K", "FnOnce() -> u8", false),
        ("", "'_, K", "TagFor<fn(u8) -> u8>", true),
        ("", "'_, K", "for<'b> TagFor<&'b u8>", true),
        ("'c, ", "'c, K", "for<'b> TagFor<&'b u8>", true),
        ("'b, ", "'b, K", "for<'b> TagFor<&'b u8>", false),
        ("'b, ", "'b, K", "for<'b> TagFor<(&'b u8, &'a u8)>", false),
        (
            "'x, ",
            "'x, K",
            "TagFor<for<'x> fn(&'x u8) -> &'x u8>",
            false,
        ),
        (
            "'c, ",
            "'c, K",
            "TagFor<for<'x> fn(&'x u8) -> &'x u8>",
            true,
        ),
    ];
    for (generics, arguments, bound, expected) in cases {
        let items = format!(
            "
            pub struct Name<'n>(pub &'n str);
            pub trait Local {{}}
            pub trait HasName {{}}
            pub trait TagFor<T: ?Sized> {{}}
            #[cgp_component(Greeter)]
            #[extend({bound})]
            pub trait CanGreet<'a, K: 'static> {{ fn greet(&self, k: &'a K); }}
            pub struct GreetHello;
            pub trait Mark<'a, K> {{}}
            impl<{generics}K> Mark<{arguments}> for GreetHello {{}}
            "
        );
        with_items(&items, |cx, _| {
            // The provider lacks the requirement, so an impl of another trait gives the lifetimes.
            let impl_did = impl_of(cx, "Mark", "GreetHello");
            let consumer = trait_named(cx.tcx, "CanGreet");
            let mark = cx.tcx.impl_trait_ref(impl_did).instantiate_identity();
            let args = mark.skip_norm_wip().args;
            let bounds = cx.tcx.clauses_of(consumer).instantiate(cx.tcx, args);
            let found = bounds
                .into_iter()
                .filter_map(|(clause, _)| clause.skip_norm_wip().as_trait_clause())
                .find(|found| {
                    let name = cx.item_name(found.def_id());
                    let whole = bound.rsplit_once("> ").map_or(bound, |(_, path)| path);
                    !name.contains("Sized") && (whole.starts_with(&name) || bound.contains(&name))
                })
                .unwrap_or_else(|| panic!("`{bound}` is a supertrait"));
            assert_eq!(
                cx.is_declarable(found, impl_did),
                expected,
                "`{bound}` for `impl<{generics}K> Mark<{arguments}>`"
            );
        });
    }
}

// Property: the postcondition of `named_items`: the trait first, by the given name or its own, and
//   then each type and trait in its arguments, at any depth. A primitive and a parameter are left.
#[test]
fn a_bound_names_its_trait_and_the_types_in_it() {
    let items = "
        pub mod one { pub struct Red; }
        pub mod two { pub struct Red; }
        pub struct Bag<T>(pub T);
        pub trait Local {}
        pub trait HasItem { type Item; }
        pub trait TagFor<T: ?Sized> {}
        #[cgp_component(Greeter)]
        #[extend(TagFor<(Bag<one::Red>, two::Red, u8, K, dyn Local, <K as HasItem>::Item)>)]
        pub trait CanGreet<K: HasItem> { fn greet(&self, k: K); }
        #[cgp_impl(new GreetHello)]
        #[uses(TagFor<(Bag<one::Red>, two::Red, u8, K, dyn Local, <K as HasItem>::Item)>)]
        impl<K: HasItem> Greeter<K> { fn greet(&self, _k: K) {} }
    ";
    let items = items.replace("dyn Local, ", "Box<dyn Local>, ");
    with_items(&items, |cx, _| {
        let impl_did = impl_of(cx, "Greeter", "GreetHello");
        let requirements = cx.trait_requirements(impl_did);
        let mut found = requirements.iter();
        let tag = found.find(|found| cx.item_name(found.trait_did) == "TagFor");
        let bound = tag.expect("the component requires it").obligation;
        let path = |item| cx.tcx.def_path(item).to_string_no_crate_verbose();
        let named = |name| -> Vec<(String, String)> {
            let items = cx.named_items(bound, name).into_iter();
            items.map(|(name, item)| (name, path(item))).collect()
        };
        for (given, trait_name) in [(None, "TagFor"), (Some("Tagged"), "Tagged")] {
            let mut items = named(given);
            assert_eq!(
                items.remove(0),
                (trait_name.to_owned(), "::TagFor".to_owned())
            );
            items.retain(|(name, _)| !["Box", "Global"].contains(&&**name));
            let items: Vec<(&str, &str)> = items.iter().map(|(a, b)| (&**a, &**b)).collect();
            assert_eq!(
                items,
                [
                    ("Bag", "::Bag"),
                    ("Red", "::one::Red"),
                    ("Red", "::two::Red"),
                    ("Local", "::Local"),
                    ("HasItem", "::HasItem"),
                ]
            );
        }
    });
}

// Property: the bounds of a component come in the order of `trait_requirements`' contract, each as
//   often as the trait has it, also those on a type that is no parameter, and none that is on a
//   type of the trait's own.
// Concern: a reader could take the order for that of the component's source.
#[test]
fn the_requirements_of_a_component_stand_in_the_order_of_its_provider_trait() {
    let items = "
        pub trait HasName {}
        pub trait HasAge {}
        pub trait HasTag {}
        pub trait CanBorrow<'a> {}

        #[cgp_component(Greeter)]
        #[use_type(HasErrorType.Error)]
        #[extend(HasName, for<'b> CanBorrow<'b>)]
        pub trait CanGreet<Item>: HasAge
        where
            Vec<Item>: Clone,
            Self: HasTag + HasName,
        {
            type Output: Default;
            fn greet(&self, item: Item) -> Result<(), Error>;
        }

        #[cgp_impl(new GreetHello)]
        #[uses(HasName, HasAge, HasTag, for<'b> CanBorrow<'b>)]
        #[use_type(HasErrorType.Error)]
        impl<T> Greeter<T> where Vec<T>: Clone {
            type Output = u8;
            fn greet(&self, _item: T) -> Result<(), Error> { Ok(()) }
        }
    ";
    with_items(items, |cx, _| {
        let impl_did = impl_of(cx, "Greeter", "GreetHello");
        let context = cx.impl_header(impl_did).first_argument.expect("a context");
        assert_eq!(
            bounds_on(cx, impl_did, context),
            [
                "Sized",
                "HasTag",
                "HasName",
                "HasAge",
                "HasName",
                "for<'b> CanBorrow<'b>",
                "HasErrorType",
            ]
        );
        let all: Vec<String> = cx
            .trait_requirements(impl_did)
            .into_iter()
            .map(|found| format!("{}: {}", found.bounded, cx.item_name(found.trait_did)))
            .collect();
        assert!(
            all.contains(&"std::vec::Vec<T>: Clone".to_owned()),
            "{all:?}"
        );
        assert!(
            !all.iter().any(|bound| bound.ends_with("Default")),
            "{all:?}"
        );
    });
}

// Property: the postcondition of `error_bounds`: a bound is followed by its supertraits on the same
//   type, each once, and is written with its arguments and by the compiler's own printing of paths.
//   Only the UI suite shows the paths that an error leaves out, since a test compiles without that.
// Concern: the compiler shortens a long bound in an error, which then differs from its whole text.
// Handled: the text is shortened as `short_string` does, whose limit a long bound here passes.
#[test]
fn a_bound_is_written_as_an_error_writes_it() {
    let long = ["Vec<Vec<Vec<Vec<Vec<Vec<Vec<Vec<u8>>>>>>>>"; 6].join(", ");
    let items = format!(
        "
        pub mod one {{ pub trait HasTag {{}} }}
        pub mod two {{ pub trait HasTag {{}} }}
        pub trait HasBase {{}}
        pub trait HasMiddle: HasBase + Clone {{}}
        pub trait HasMore: HasMiddle + HasBase where u8: Copy {{}}
        pub trait TagFor<Tag> {{}}
        #[cgp_component(Greeter)]
        #[extend(HasMore, one::HasTag, TagFor<Vec<Self>>, for<'b> TagFor<&'b u8>, TagFor<({long})>)]
        pub trait CanGreet {{ fn greet(&self); }}
        #[cgp_impl(new GreetHello)]
        #[uses(HasMore, one::HasTag, TagFor<Vec<Self>>, for<'b> TagFor<&'b u8>, TagFor<({long})>)]
        impl Greeter {{ fn greet(&self) {{}} }}
        "
    );
    with_items(&items, |cx, _| {
        let impl_did = impl_of(cx, "Greeter", "GreetHello");
        let context = cx.impl_header(impl_did).first_argument.expect("a context");
        let requirements = cx.trait_requirements(impl_did).into_iter();
        let on_context: Vec<_> = requirements
            .filter(|found| found.bounded == context && cx.item_name(found.trait_did) != "Sized")
            .map(|found| cx.error_bounds(found.obligation, impl_did))
            .collect();
        let [more, tag, own, borrowed, long] = &on_context[..] else {
            panic!("the component requires five traits: {on_context:?}");
        };
        let mut supertraits: Vec<_> = more.iter().map(|one| &*one.trait_path).collect();
        assert_eq!(supertraits.remove(0), "HasMore");
        supertraits.retain(|name| !name.ends_with("Sized"));
        supertraits.sort_unstable();
        assert_eq!(supertraits, ["HasBase", "HasMiddle", "std::clone::Clone"]);
        assert!(
            more.iter()
                .all(|one| one.bound == format!("__Context__: {}", one.trait_path))
        );
        assert_eq!(tag[0].trait_path, "one::HasTag");
        assert_eq!(
            own[0].bound,
            "__Context__: TagFor<std::vec::Vec<__Context__>>"
        );
        assert_eq!(borrowed[0].bound, "for<'b> __Context__: TagFor<&'b u8>");
        assert!(long[0].bound.ends_with(", _, _)>"), "{:?}", long[0]);
        assert!(long[0].bound.starts_with("__Context__: TagFor<"));
    });
}

// Property: a bound has the types that its own trait gives on the type, with the trait's arguments,
//   and those of its supertraits stand with them. A type with a parameter of its own is left out,
//   and so are the types of a bound over every lifetime.
#[test]
fn a_bound_has_the_types_that_its_trait_gives() {
    let items = "
        pub mod parts { pub trait HasPart { type Part; type PartOf<T>; const LAST: u8; } }
        pub trait HasItem<Kind>: parts::HasPart { type Item; type Rest; }
        pub trait IsLent<'a> { type Lent; }
        #[cgp_component(Greeter)]
        #[extend(HasItem<Vec<u8>>, for<'b> IsLent<'b>)]
        pub trait CanGreet { fn greet(&self); }
        #[cgp_impl(new GreetHello)]
        #[uses(HasItem<Vec<u8>>, for<'b> IsLent<'b>)]
        impl Greeter { fn greet(&self) {} }
        ";
    with_items(items, |cx, _| {
        let impl_did = impl_of(cx, "Greeter", "GreetHello");
        let types_of = |name: &str| {
            let mut requirements = cx.trait_requirements(impl_did).into_iter();
            let found = requirements
                .find(|found| cx.item_name(found.trait_did) == name)
                .expect("the component requires the trait");
            let bounds = cx.error_bounds(found.obligation, impl_did);
            let types = bounds.into_iter().map(|bound| bound.types);
            types.filter(|types| !types.is_empty()).collect::<Vec<_>>()
        };
        assert_eq!(
            types_of("HasItem"),
            [
                vec![
                    "<__Context__ as HasItem<std::vec::Vec<u8>>>::Item",
                    "<__Context__ as HasItem<std::vec::Vec<u8>>>::Rest"
                ],
                vec!["<__Context__ as parts::HasPart>::Part"],
            ]
        );
        assert_eq!(types_of("IsLent"), [[""; 0]; 0]);
    });
}

// Property: a bound with an associated type is written as it stands and with the type that the impl
//   settles it to, from an impl of the program or from a declaration, and alone when it stays open.
// Concern: the compiler checks a header with its associated types resolved, so the error on
//   `TagFor<Item>` of a provider for `<u8 as HasOut>::Out` names the type behind it.
// Handled: the bound is also written with the types that its associated types stand for.
#[test]
fn a_bound_over_an_associated_type_is_written_in_both_forms() {
    let items = "
        pub trait TagFor<Tag> {}
        pub trait HasOut { type Out; }
        impl HasOut for u8 { type Out = u16; }
        #[cgp_component(Greeter)]
        #[extend(TagFor<Item>)]
        pub trait CanGreet<Item> { fn greet(&self); }
        #[cgp_impl(new GreetOut)]
        #[uses(TagFor<Vec<<u8 as HasOut>::Out>>)]
        impl Greeter<Vec<<u8 as HasOut>::Out>> { fn greet(&self) {} }
        #[cgp_impl(new GreetPinned<Item>)]
        #[uses(TagFor<Item::Out>)]
        impl<Item: HasOut<Out = i32>> Greeter<<Item as HasOut>::Out> { fn greet(&self) {} }
        #[cgp_impl(new GreetOpen<Item>)]
        #[uses(TagFor<Item::Out>)]
        impl<Item: HasOut> Greeter<Item::Out> { fn greet(&self) {} }
    ";
    with_items(items, |cx, _| {
        for (provider, expected) in [
            (
                "GreetOut",
                &[
                    "TagFor<std::vec::Vec<<u8 as HasOut>::Out>>",
                    "TagFor<std::vec::Vec<u16>>",
                ][..],
            ),
            (
                "GreetPinned<Item>",
                &["TagFor<<Item as HasOut>::Out>", "TagFor<i32>"],
            ),
            ("GreetOpen<Item>", &["TagFor<<Item as HasOut>::Out>"]),
        ] {
            let impl_did = impl_of(cx, "Greeter", provider);
            let requirements = cx.trait_requirements(impl_did).into_iter();
            let mut tag = requirements.filter(|found| cx.item_name(found.trait_did) == "TagFor");
            let tag = tag.next().expect("the component requires a tag").obligation;
            let written: Vec<_> = cx
                .error_bounds(tag, impl_did)
                .into_iter()
                .map(|one| one.trait_path)
                .filter(|path| !path.ends_with("Sized"))
                .collect();
            assert_eq!(written, expected, "of `{provider}`");
        }
    });
}

// Property: the postcondition of `items_around`: each trait with an item around the place, and then
//   each impl with an item around it or a name at it in its header.
// Concern: a component's default method is in its two traits and in no impl of the program, and a
//   bound of a component is copied into impls.
// Handled: the names in the bounds of an impl are searched too.
// Concern: a macro gives `Self` another place than the name after it, so the place of the whole
//   path does not hold the name.
// Handled: the place of the name itself decides.
#[test]
fn a_place_is_in_the_items_around_it() {
    let items = "
        pub trait HasMark { type Mark; }
        pub trait HasDot { type Dot; }
        #[cgp_component(Greeter)]
        pub trait CanGreet<Item> where Self: HasDot<Dot: Default> {
            type Output: Clone;
            fn greet(&self, _early: u8) { let _default = 1; }
        }
        #[cgp_impl(new GreetHello<Inner>)]
        #[uses(HasMark, HasDot<Dot: Default>, AsRef<i8>)]
        impl<Inner: From<i16>> Greeter<(i32, Self::Mark)>
        where
            Self::Mark: Copy,
            Inner: Into<<Self as HasMark>::Mark>,
        {
            type Output = i64;
            fn greet(&self, _late: u8) { let _nested = || { let _inner = 1; }; }
        }
        pub struct Bag<T>(pub T);
        impl<T> Bag<T> { pub const SIZE: usize = { 7 }; pub fn own(&self) { let _own = 1; } }
        pub fn free() where u8: Copy { let _free = 1; }
    ";
    with_items(items, |cx, source| {
        let names = |found: &[ItemAround<ReaderCx<'_>>]| -> Vec<String> {
            let items = found.iter().map(|item| match *item {
                ItemAround::<ReaderCx<'_>>::Trait(did) => cx.item_name(did),
                ItemAround::<ReaderCx<'_>>::Impl(did) => {
                    format!("impl {}", cx.tcx.type_of(did).skip_binder())
                }
            });
            items.collect()
        };
        let around = |text: &str| names(&cx.items_around(last_place_of(cx.tcx, source, text)));
        for text in ["_early", "let _default = 1;"] {
            assert_eq!(around(text)[..2], ["CanGreet", "Greeter"], "at `{text}`");
        }
        for text in ["_late", "let _nested", "let _inner = 1;", "i64"] {
            assert_eq!(around(text), ["impl GreetHello<Inner>"], "at `{text}`");
        }
        // The macro copies the bounds into the impl of the provider's marker, after the provider's.
        let copied = ["impl GreetHello<Inner>"; 2];
        // A name that the macro writes stands at the whole attribute.
        for text in ["i8", "i16", "i32", "new GreetHello"] {
            assert_eq!(around(text), copied, "at `{text}`");
        }
        for before in ["Self::", "HasMark>::"] {
            let path = last_place_of(cx.tcx, source, &format!("{before}Mark"));
            let name = path.with_lo(path.lo() + BytePos::from_usize(before.len()));
            assert_eq!(names(&cx.items_around(name)), copied, "after `{before}`");
        }
        for text in ["{ 7 }", "let _own = 1;"] {
            assert_eq!(around(text), ["impl Bag<T>"], "at `{text}`");
        }
        for text in ["let _free = 1;", "Bag<T>", "u8: Copy"] {
            assert_eq!(around(text), Vec::<String>::new(), "at `{text}`");
        }
    });
}

// Property: an item inside the body of another one hides the outer one, for a place in the inner
//   item alone, whatever kinds of items the two are.
// Concern: the inner item cannot use the context of the outer one, so an import on one of them does
//   not serve the other.
// Handled: an item with another one of them inside it is left out.
#[test]
fn an_inner_item_hides_the_one_around_it() {
    let items = "
        pub struct Bag;
        #[cgp_component(Greeter)]
        pub trait CanGreet {
            fn greet(&self) {
                #[cgp_impl(new GreetInside)]
                impl Greeter { fn greet(&self) { let _in_default = 1; } }
                let _after_default = 1;
            }
        }
        #[cgp_impl(new GreetAround)]
        impl Greeter {
            fn greet(&self) {
                let _before = 1;
                let _closure = || {
                    impl Bag { fn own(&self) { let _by_hand = 1; } }
                };
                #[cgp_fn]
                fn wave(&self, _argument: u16) { let _in_function = 1; }
                fn helper() { let _in_helper = 1; }
            }
        }
    ";
    with_items(items, |cx, source| {
        let around = |text: &str| -> Vec<String> {
            let found = cx.items_around(last_place_of(cx.tcx, source, text));
            let names = found.into_iter().map(|item| match item {
                ItemAround::<ReaderCx<'_>>::Trait(did) => cx.item_name(did),
                ItemAround::<ReaderCx<'_>>::Impl(did) => {
                    format!("impl {}", cx.tcx.type_of(did).skip_binder())
                }
            });
            names.collect()
        };
        for (text, expected) in [
            ("_by_hand", &["impl Bag"][..]),
            ("u16", &["impl __Context__"]),
            ("_in_function", &["impl __Context__"]),
            ("_before", &["impl GreetAround"]),
            ("_in_helper", &["impl GreetAround"]),
        ] {
            assert_eq!(around(text), expected, "at `{text}`");
        }
        // The macro copies the default body, and what stands in it, into the provider trait.
        let inside = ["CanGreet", "Greeter"].map(|of| format!("impl {of}::greet::GreetInside"));
        assert_eq!(around("_in_default"), inside);
        assert_eq!(around("_after_default")[0], "CanGreet");
    });
}

// Property: a name in a bound that a component has on its context is in the impls that the macro
//   copies the bound into, and in no trait.
#[test]
fn a_bound_of_a_component_is_in_its_impls_alone() {
    let items = "
        pub trait HasMark { type Mark; }
        #[cgp_component(Greeter)]
        #[extend(HasMark, From<i8>)]
        pub trait CanGreet where Self: Into<i16> { fn greet(&self); }
    ";
    with_items(items, |cx, source| {
        for text in ["i8", "i16"] {
            let found = cx.items_around(last_place_of(cx.tcx, source, text));
            assert!(!found.is_empty(), "at `{text}`");
            for item in found {
                let ItemAround::<ReaderCx<'_>>::Impl(did) = item else {
                    panic!("a trait is around `{text}`: {item:?}");
                };
                let of = cx.impl_header(did).trait_did;
                assert!(["CanGreet", "Greeter", "IsProviderFor"].contains(&&*cx.item_name(of)));
            }
        }
    });
}

// Property: an impl for a type parameter alone, or for an associated type, is a blanket impl, also
//   one of another crate's trait.
#[test]
fn an_impl_for_every_type_is_a_blanket_impl() {
    let items = "
        #[cgp_fn]
        pub fn wave(&self) {}
        pub trait Plain {}
        pub trait ForOutput {}
        impl ForOutput for <u8 as std::ops::Add>::Output {}
        impl Plain for u8 {}
        impl<T> Plain for &T {}
        impl<T> Plain for Vec<T> {}
    ";
    with_items(items, |cx, _| {
        let impls = |name: &str| cx.blanket_impls(trait_named(cx.tcx, name));
        assert_eq!(impls("Wave"), [impl_of(cx, "Wave", "__Context__")]);
        assert_eq!(impls("Plain"), []);
        let [of_output] = impls("ForOutput")[..] else {
            panic!("one impl for an associated type is listed");
        };
        assert_eq!(
            cx.tcx.type_of(of_output).skip_binder().to_string(),
            "<u8 as std::ops::Add>::Output"
        );
        let foreign = impls("Into");
        assert!(!foreign.is_empty() && foreign.iter().all(|did| !did.is_local()));
    });
}

// Property: the types of a trait are listed by name in the order of its declaration, without its
//   other items.
// Concern: a method that returns an `impl Trait` or is an `async fn` gives a type without a name,
//   and the compiler panics when it is asked for one.
// Handled: `associated_types` leaves such a type out.
#[test]
fn the_types_of_a_trait_stand_in_the_order_of_its_declaration() {
    let items = "
        pub trait Shape { fn area(&self); type Unit; const SIDES: usize; type Scalar; }
        pub trait Scale: Shape { fn scales(&self) -> impl Iterator<Item = u8>; }
        #[allow(async_fn_in_trait)]
        pub trait Load { fn list(&self) -> impl Iterator<Item = u8>; type Item; async fn load(&self); }
        pub trait Empty {}
    ";
    with_items(items, |cx, _| {
        for (name, expected) in [
            ("Shape", &["Unit", "Scalar"][..]),
            ("Scale", &[]),
            ("Load", &["Item"]),
            ("Empty", &[]),
        ] {
            let types = cx.associated_types(trait_named(cx.tcx, name));
            assert_eq!(types, expected, "of `{name}`");
        }
    });
}

// Property: a trait is found by the name of a type that it declares, in any module and crate, and
//   not by that of another item.
#[test]
fn a_trait_is_found_by_a_type() {
    let items = "
        pub mod first { pub trait HasShape { type Outline; } }
        #[allow(non_upper_case_globals)]
        pub mod second { pub trait HasShape { fn outline(&self); const Outline: u8; } }
    ";
    with_items(items, |cx, _| {
        let first = definition_of(cx.tcx, "first::HasShape");
        assert_eq!(cx.traits_with_type("Outline"), [first]);
        assert_eq!(cx.traits_with_type("outline"), []);
        let foreign = trait_named(cx.tcx, "HasErrorType");
        assert!(!foreign.is_local() && cx.traits_with_type("Error").contains(&foreign));
    });
}

// Property: the postcondition of `trait_of_path`: the trait is the one that the path resolves to,
//   by any name and among several of one name, in a signature, a body, and a header, whether or
//   not the trait declares the last name.
// Concern: the compiler could keep nothing of a path whose last name it did not find.
// Handled: name resolution records each name of a path as it finds it.
#[test]
fn a_path_goes_through_the_trait_that_it_resolves_to() {
    let items = "
        pub mod first { pub trait HasShape { type Outline; } }
        pub mod second { pub trait HasShape { type Surface; } }
        use first::HasShape as Renamed;
        pub mod opened { pub use super::second::HasShape as Shape; }
        use opened::*;
        pub struct Bag<T>(T);
        impl<T: Renamed + Shape> Bag<T> where <T as Renamed>::InWhere: Clone {
            pub fn signature(_: <T as first::HasShape>::InSignature) {}
            pub fn body() { let _ = || { let _: Vec<<T as Shape>::InBody> = Vec::new(); }; }
            pub fn declared(_: <T as Renamed>::Outline) {}
        }
        pub fn other() -> std::vec::NotAType { T::NoTrait }
    ";
    with_unresolved_items(items, |cx, source| {
        let of = |name: &str| cx.trait_of_path(last_place_of(cx.tcx, source, name));
        let first = Some(definition_of(cx.tcx, "first::HasShape"));
        let second = Some(definition_of(cx.tcx, "second::HasShape"));
        for (name, expected) in [
            ("InWhere", first),
            ("InSignature", first),
            ("Outline", first),
            ("InBody", second),
            ("NotAType", None),
            ("NoTrait", None),
            ("other", None),
        ] {
            assert_eq!(of(name), expected, "before `{name}`");
        }
    });
}

// Property: the text before a place is the file up to its first byte.
#[test]
fn the_text_before_a_place_ends_at_it() {
    with_items(
        "pub fn greet() -> std::vec::Vec<u8> { todo!() }",
        |cx, source| {
            let before = cx
                .text_before(last_place_of(cx.tcx, source, "Vec<u8>"))
                .expect("the source");
            assert_eq!(before, source[..source.find("Vec<u8>").expect("a type")]);
            assert!(before.ends_with("std::vec::"));
        },
    );
}

// Property: the postcondition of `bare_types`, for a trait and for an impl: the places of the name
//   in each part of the item, and none of a name that resolves, has arguments, stands behind a
//   path, is no type, or is in an item inside a body.
// Concern: a definition inside a method cannot use the context, so the import leaves its names.
// Handled: the search does not enter an item inside a body.
#[test]
fn a_bare_type_is_listed_by_its_place() {
    let items = "
        pub struct Known;
        pub trait Load<T> { type Out; fn load(&self, out: Gone) -> [Gone; 1] { loop {} } }
        pub struct Bag;
        impl Load<(u8, Gone)> for Bag
        where
            Vec<Gone>: Clone,
        {
            type Out = Option<Gone>;
            fn load(&self, known: Known) -> Gone {
                let nested = || { let inner: &Gone = loop {}; };
                let other: Gone<u8> = loop {};
                let behind: self::Gone = loop {};
                let another: Lost = loop {};
                let value = Gone;
                fn helper(late: Gone) {}
                loop {}
            }
        }
    ";
    with_unresolved_items(items, |cx, source| {
        let places = |item, name| -> Vec<(u32, u32)> {
            let mut found: Vec<_> = cx.bare_types(item, name).into_iter().collect();
            found.sort_by_key(|place| place.lo);
            found
                .into_iter()
                .map(|place| (place.lo, place.hi))
                .collect()
        };
        let expected = |texts: &[(&str, &str)]| -> Vec<(u32, u32)> {
            let each = texts.iter().map(|(text, name)| {
                let whole = bytes(cx, source, text);
                let start = text.find(name).expect("the text has the name");
                let lo = whole.lo + u32::try_from(start).expect("a short text");
                (lo, lo + u32::try_from(name.len()).expect("a short name"))
            });
            each.collect()
        };
        let trait_did = definition_of(cx.tcx, "Load");
        assert_eq!(
            places(trait_did, "Gone"),
            expected(&[("out: Gone", "Gone"), ("[Gone; 1]", "Gone")])
        );
        let mut impls = cx.tcx.hir_crate_items(()).free_items();
        let impl_did = impls
            .find(|id| matches!(cx.tcx.hir_item(*id).kind, rustc_hir::ItemKind::Impl(_)))
            .expect("the program has an impl")
            .owner_id
            .to_def_id();
        assert_eq!(
            places(impl_did, "Gone"),
            expected(&[
                ("(u8, Gone)", "Gone"),
                ("Vec<Gone>", "Gone"),
                ("Option<Gone>", "Gone"),
                ("-> Gone {", "Gone"),
                ("&Gone", "Gone"),
            ])
        );
        assert_eq!(places(impl_did, "Lost"), expected(&[("Lost", "Lost")]));
        for name in ["Known", "Never"] {
            assert_eq!(places(impl_did, name), [], "`{name}`");
        }
    });
}
