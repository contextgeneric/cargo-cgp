//! What the compiler's context answers about a bound below a dispatch walk, about the traits that
//! are dispatched, and about a bound on a provider.

use cargo_cgp_dispatch::{
    BoundParts, CanCheckVariant as _, CanFindPayloadImpl as _, CanReadBoundParts as _,
    CanReadProviderBound as _, CanRecognizeAutoDispatch as _, CanRecognizeLocalPayload as _,
    CanRecognizeUseContext as _,
};
use cargo_cgp_driver::resolve::query::RustcFactTypes;

use crate::driver::causes::obligation;
use crate::driver::subject::{trait_named, with_subject};

// Property: a bound has the trait that it asks for and the type that it is on, without its
//   lifetimes, whatever arguments the trait takes.
#[test]
fn a_bound_has_its_trait_and_its_type() {
    let items = "pub trait IsLent<T> {}";
    with_subject(items, "Subject = (&'static str, u8)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let expected = BoundParts::<RustcFactTypes<'_>> {
            trait_did: trait_named(cx.tcx, "IsLent"),
            owner: cx.tcx.erase_and_anonymize_regions(types[0]),
        };
        assert_ne!(expected.owner, types[0], "the type has a lifetime");
        assert_eq!(cx.bound_parts(obligation(cx, "IsLent", types)), expected);
    });
}

// Property: a trait is dispatched by `#[cgp_auto_dispatch]` exactly when an impl for a parameter
//   asks for a walk. Neither trait of a component is, although `#[derive_dispatch]` gives it a
//   walk, and neither is a walk or a trait with another impl for every type.
#[test]
fn only_a_trait_with_an_impl_over_a_walk_is_dispatched() {
    let items = "#[cgp_auto_dispatch]\n\
                 pub trait HasArea { fn area(&self) -> f64; }\n\
                 #[cgp_component(Encoder)]\n\
                 #[derive_dispatch]\n\
                 pub trait CanEncode<T> { fn encode(&self, #[dispatch] value: &T) -> String; }\n\
                 pub trait IsMarked {}\n\
                 impl<T: HasArea> IsMarked for T {}";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("HasArea", true),
            ("__CgpDispatchWalk__HasArea__area", false),
            ("CanEncode", false),
            ("Encoder", false),
            ("IsMarked", false),
            ("Clone", false),
        ] {
            let found = cx.is_auto_dispatch_trait(trait_named(cx.tcx, name));
            assert_eq!(found, expected, "`{name}`");
        }
    });
}

// Property: exactly the `UseContext` of CGP stands for the context.
#[test]
fn only_the_use_context_of_cgp_stands_for_the_context() {
    let items = "pub mod own { pub struct UseContext; }\npub struct App;";
    for (ty, expected) in [
        ("cgp::core::component::UseContext", true),
        ("own::UseContext", false),
        ("App", false),
        ("&'static cgp::core::component::UseContext", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, ty, _| {
            assert_eq!(cx.is_use_context(ty), expected, "`{ty}`");
        });
    }
}

// Property: a bound on a provider is an obligation for the first type that its trait takes, past a
//   lifetime of the component, with every lifetime erased. A trait without a type has no context.
#[test]
fn a_bound_on_a_provider_names_its_context() {
    let items = "pub struct Lent<'a>(pub &'a str);\n\
                 #[cgp_component(BookReader)]\n\
                 pub trait CanReadBook<'a, T> { fn read(&self, value: &'a T); }\n\
                 pub struct ReadIt;\n\
                 pub trait IsPriced {}";
    let alias = "Subject = (ReadIt, Lent<'static>, u8)";
    with_subject(items, alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let bound = obligation(cx, "BookReader", types);
        let (asked, context) = cx.provider_bound(bound).expect("a context");
        assert_eq!(context, cx.tcx.erase_and_anonymize_regions(types[1]));
        assert_ne!(context, types[1], "the context has a lifetime");
        let erased = cx.tcx.erase_and_anonymize_regions(bound);
        assert_eq!(asked.skip_binder().trait_ref, erased);
        let without = obligation(cx, "IsPriced", &types[..1]);
        assert_eq!(cx.provider_bound(without), None);
    });
}

// Property: an impl counts for every type of the kind that it is written for: a struct with other
//   arguments, or a built-in type of the same form. One for a type parameter counts for none.
#[test]
fn an_impl_counts_for_the_kind_of_its_type() {
    let items = "pub trait IsPriced {}\n\
                 pub trait IsMarked {}\n\
                 pub struct Tagged<T>(pub T);\n\
                 pub struct Coin;\n\
                 impl IsPriced for Tagged<u8> {}\n\
                 impl IsPriced for &'static u8 {}\n\
                 impl IsPriced for (u8, u8) {}\n\
                 impl IsPriced for u16 {}\n\
                 impl IsMarked for Coin {}\n\
                 impl<T: IsMarked> IsPriced for T {}\n\
                 pub trait HasUnit { type Unit; }\n\
                 impl HasUnit for Coin { type Unit = u16; }";
    for (alias, expected) in [
        ("Subject = Tagged<u8>", true),
        ("Subject = Tagged<Coin>", true),
        ("Subject = &'static Coin", true),
        ("Subject = &'static mut u8", false),
        ("Subject = (Coin, Coin)", true),
        ("Subject = (u8, u8, u8)", false),
        ("Subject = u16", true),
        ("Subject = u8", false),
        ("Subject = Coin", false),
        ("Subject<T> = T", false),
        ("Subject = <Coin as HasUnit>::Unit", false),
    ] {
        with_subject(items, alias, |cx, ty, _| {
            let priced = trait_named(cx.tcx, "IsPriced");
            assert_eq!(cx.payload_has_impl_of(priced, ty), expected, "`{alias}`");
        });
    }
}

// Property: exactly an enum declares a variant, by its own name, whichever crate defines the enum.
#[test]
fn only_an_enum_declares_a_variant() {
    let items = "pub enum Shape { Circle(u8), Empty }\n\
                 pub struct Circle { pub width: u8 }\n\
                 pub union Bits { pub byte: u8 }";
    for (ty, variant, expected) in [
        ("Shape", "Circle", true),
        ("Shape", "Empty", true),
        ("Shape", "circle", false),
        ("Shape", "Square", false),
        ("Option<u8>", "Some", true),
        ("Circle", "Circle", false),
        ("Circle", "width", false),
        ("Bits", "byte", false),
        ("&'static Shape", "Circle", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, ty, _| {
            let found = cx.declares_variant(ty, variant);
            assert_eq!(found, expected, "`{variant}` of `{ty}`");
        });
    }
}

// Property: a payload is local when it is a type that this crate defines, also inside `Box` or
//   `Pin` at any depth. Another container of one is not, and neither is a reference, inside a `Pin`
//   either.
#[test]
fn a_payload_is_local_by_the_type_that_it_holds() {
    let items = "use std::pin::Pin;\n\
                 pub struct Square;\n\
                 pub struct Tagged<T>(pub T);\n\
                 pub union Bits { pub byte: u8 }";
    for (ty, expected) in [
        ("Square", true),
        ("Tagged<String>", true),
        ("Bits", true),
        ("Box<Square>", true),
        ("Pin<Box<Square>>", true),
        ("Box<String>", false),
        ("Vec<Square>", false),
        ("&'static Square", false),
        ("Pin<&'static Square>", false),
        ("(Square,)", false),
        ("u8", false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            assert_eq!(cx.is_local_payload(subject), expected, "`{ty}`");
        });
    }
}
