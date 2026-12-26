//! The questions on a definition, on what a component requires, and on the types that a trait
//! declares, answered by the compiler's context.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::{CanNameItem as _, CanReadByteRange, CanReadImplHeader as _};
use cargo_cgp_rustc_testing::{definition_of, last_place_of};
use cargo_cgp_undeclared_requirements::{
    CanListAssociatedItems as _, CanListBlanketImpls as _, CanListContextParamImpls as _,
    CanListMethodOwners as _, CanListTraitRequirements as _, CanPrintContextBound as _,
    CanReadPrecedingText as _, CanSearchTraits as _, MethodOwner,
};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::Ty;

use crate::rustc_undeclared_requirements::support::{ReaderCx, trait_named, with_items};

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
        assert!(bound.starts_with(&own));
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
                "CanBorrow<'b>",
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

// Property: the postcondition of `method_owners_at`: each impl or trait with a method around the
//   place, traits first.
// Concern: a component's default method is in its two traits and in no impl of the program.
#[test]
fn a_place_is_in_the_methods_around_it() {
    let items = "
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self, _early: u8) { let _default = 1; } }
        #[cgp_impl(new GreetHello)]
        impl Greeter { fn greet(&self, _late: u8) { let _nested = || { let _inner = 1; }; } }
        pub struct Bag;
        impl Bag { pub const SIZE: usize = { 7 }; pub fn own(&self) { let _own = 1; } }
        pub fn free() { let _free = 1; }
    ";
    with_items(items, |cx, source| {
        let owners = |text: &str| -> Vec<String> {
            let found = cx.method_owners_at(last_place_of(cx.tcx, source, text));
            found
                .into_iter()
                .map(|owner| match owner {
                    MethodOwner::<ReaderCx<'_>>::Trait(did) => cx.item_name(did),
                    MethodOwner::<ReaderCx<'_>>::Impl(did) => {
                        format!("impl {}", cx.tcx.type_of(did).skip_binder())
                    }
                })
                .collect()
        };
        for text in ["_early", "let _default = 1;"] {
            assert_eq!(owners(text)[..2], ["CanGreet", "Greeter"], "at `{text}`");
        }
        for text in ["_late", "let _nested", "let _inner = 1;"] {
            assert_eq!(owners(text), ["impl GreetHello"], "at `{text}`");
        }
        assert_eq!(owners("let _own = 1;"), ["impl Bag"]);
        for text in ["{ 7 }", "let _free = 1;", "new GreetHello"] {
            assert_eq!(owners(text), Vec::<String>::new(), "at `{text}`");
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

// Property: the items of a trait are listed in the order of its declaration, and its types by name.
// Concern: a method that returns an `impl Trait` or is an `async fn` gives a type without a name,
//   and the compiler panics when it is asked for one.
// Handled: `associated_types` leaves such a type out.
#[test]
fn the_items_of_a_trait_stand_in_the_order_of_its_declaration() {
    let items = "
        pub trait Shape { fn area(&self); type Unit; const SIDES: usize; type Scalar; }
        pub trait Scale: Shape { fn scales(&self) -> impl Iterator<Item = u8>; }
        #[allow(async_fn_in_trait)]
        pub trait Load { fn list(&self) -> impl Iterator<Item = u8>; type Item; async fn load(&self); }
        pub trait Empty {}
    ";
    with_items(items, |cx, _| {
        let of = |name: &str| trait_named(cx.tcx, name);
        let listed = cx.associated_items(of("Shape"));
        let names: Vec<_> = listed.into_iter().map(|item| cx.item_name(item)).collect();
        assert_eq!(names, ["area", "Unit", "SIDES", "Scalar"]);
        assert_eq!(cx.associated_types(of("Shape")), ["Unit", "Scalar"]);
        assert_eq!(
            cx.associated_items(of("Scale")).len(),
            2,
            "the method and its result"
        );
        assert_eq!(cx.associated_types(of("Scale")), Vec::<String>::new());
        assert_eq!(cx.associated_types(of("Load")), ["Item"]);
        assert_eq!(cx.associated_items(of("Empty")), []);
        assert_eq!(cx.associated_types(of("Empty")), Vec::<String>::new());
    });
}

// Property: a trait is found by the name of its declaration, in any module and crate, and by the
//   name of a type that it declares.
#[test]
fn a_trait_is_found_by_its_own_name_or_by_a_type() {
    let items = "
        pub mod first { pub trait HasShape { type Outline; } }
        #[allow(non_upper_case_globals)]
        pub mod second { pub trait HasShape { fn outline(&self); const Outline: u8; } }
        pub use first::HasShape as Renamed;
    ";
    with_items(items, |cx, _| {
        let first = definition_of(cx.tcx, "first::HasShape");
        let second = definition_of(cx.tcx, "second::HasShape");
        assert_eq!(cx.traits_named("HasShape"), [first, second]);
        assert_eq!(cx.traits_named("Renamed"), []);
        assert_eq!(cx.traits_with_type("Outline"), [first]);
        assert_eq!(cx.traits_with_type("outline"), []);
        let foreign = cx.traits_named("HasErrorType");
        assert_eq!(foreign, [trait_named(cx.tcx, "HasErrorType")]);
        assert!(!foreign[0].is_local() && cx.traits_with_type("Error").contains(&foreign[0]));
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
