//! The cause of a payload that lacks a dispatched trait, and what gives a dispatched variant's
//! associated type, over the walks that the macros generate.

use cargo_cgp_bounds::{CanFindDispatchedOwner as _, DispatchMismatchOwner};
use cargo_cgp_dispatch::{FieldlessVariant, PayloadFix, PayloadWithoutTrait};
use cargo_cgp_leaf::Leaf;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_context::causes::{Unmet, cause_of, obligation};
use crate::rustc_context::subject::with_subject;

/// `Shape` is dispatched for `HasArea`, which `Circle` implements and `Square` does not. `Tagged`
/// implements it for one argument alone, and `HasPlace` is a trait that nothing dispatches.
const SHOP: &str = "#[cgp_auto_dispatch]\n\
                    pub trait HasArea { fn area(&self) -> f64; }\n\
                    pub trait HasPlace {}\n\
                    pub struct Circle;\n\
                    impl HasArea for Circle { fn area(&self) -> f64 { 1.0 } }\n\
                    pub struct Square;\n\
                    pub struct Tagged<T>(pub T);\n\
                    impl HasArea for Tagged<u8> { fn area(&self) -> f64 { 1.0 } }\n\
                    #[derive(CgpData)]\n\
                    pub enum Shape { Circle(Circle), Square(Square) }\n\
                    pub struct App;";

/// The walk's step for the variant `Square` with the payload `payload`.
fn step(payload: &str) -> String {
    format!("Enum! {{ Square({payload}) }}, Circle")
}

/// The cause of the bound `bound` on `payload` below the walk's step for a variant that holds
/// `held`, on the context `context`.
fn below_step(context: &str, bound: &str, payload: &str, held: &str) -> Option<Leaf> {
    let above = step(held);
    let unmet = Unmet::bound(bound, payload).below("__CgpDispatchWalk__HasArea__area", &above);
    cause_of(SHOP, Unmet { context, ..unmet })
}

/// The cause of the payload `payload` of the variant `Square`, of the enum `owner`.
fn payload(payload: &str, owner: Option<&str>, local: bool) -> Option<Leaf> {
    Some(Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
        payload: payload.to_owned(),
        variant: "Square".to_owned(),
        trait_name: "HasArea".to_owned(),
        owner: owner.map(str::to_owned),
        fix: PayloadFix { local },
    }))
}

// Property: a payload without the trait names its variant and the enum. It counts as local when it
//   is a type of the crate, also in a `Box` and behind a reference.
#[test]
fn a_payload_without_the_trait_names_its_variant() {
    for (ty, local) in [
        ("Square", true),
        ("Box<Square>", true),
        ("Box<Box<Square>>", true),
        ("Box<String>", false),
        ("Vec<Square>", false),
        ("String", false),
        ("u8", false),
        ("&'static Square", true),
        ("&'static String", false),
    ] {
        let found = below_step("Shape", "HasArea", ty, ty);
        // The lifetime of a payload is erased.
        let shown = ty.replace("&'static ", "&");
        assert_eq!(found, payload(&shown, Some("Shape"), local), "`{ty}`");
    }
}

// Property: the enum is named only where the context is one that declares the variant.
#[test]
fn only_an_enum_with_the_variant_is_named() {
    for context in ["App", "Option<u8>", "u8"] {
        let found = below_step(context, "HasArea", "Square", "Square");
        assert_eq!(found, payload("Square", None, true), "on `{context}`");
    }
}

// Property: a variant without a field has no payload to name.
#[test]
fn a_fieldless_variant_has_no_payload() {
    let unmet = Unmet::bound("HasArea", "cgp::core::field::types::Nil").below(
        "__CgpDispatchWalk__HasArea__area",
        "Enum! { Square }, Circle",
    );
    for (context, owner) in [("Shape", Some("Shape")), ("App", None)] {
        let expected = Leaf::FieldlessVariant(FieldlessVariant {
            variant: "Square".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: owner.map(str::to_owned),
        });
        assert_eq!(cause_of(SHOP, Unmet { context, ..unmet }), Some(expected));
    }
}

/// Check that a bound is an ordinary one.
fn check_ordinary(found: Option<Leaf>) {
    assert!(matches!(found, Some(Leaf::Bound(_))), "{found:?}");
}

// Property: a bound on another type than the payload, or on a trait that is not dispatched, is an
//   ordinary one.
#[test]
fn another_bound_below_a_step_is_an_ordinary_one() {
    check_ordinary(below_step("Shape", "HasArea", "Square", "String"));
    check_ordinary(below_step("Shape", "HasPlace", "Square", "Square"));
}

// Property: a payload whose type has an impl of its own is an ordinary bound, also where that impl
//   is for another argument, as an unmet bound leaves it.
#[test]
fn a_payload_with_an_impl_of_its_own_is_an_ordinary_bound() {
    check_ordinary(below_step("Shape", "HasArea", "Tagged<u16>", "Tagged<u16>"));
}

// Property: a bound without an obligation above it is an ordinary one, and so is one below another
//   trait or below a type that lists no variant.
#[test]
fn a_bound_below_no_step_is_an_ordinary_one() {
    let unmet = Unmet::bound("HasArea", "Square");
    let above = [
        None,
        Some(("HasPlace", "Enum! { Square(Square) }")),
        Some(("__CgpDispatchWalk__HasArea__area", "Square, Circle")),
    ];
    for parent in above {
        check_ordinary(cause_of(SHOP, Unmet { parent, ..unmet }));
    }
}

/// An enum's payload `Pen` is dispatched to the provider that the context wires for it. `App`
/// wires it by `open`, `Joined` by a namespace, and `Bundled` through an aggregate provider.
/// `Direct` implements the consumer trait itself, `Looped` wires `Pen` back to itself, `Tabled`
/// wires a `UseDelegate` table, and `Ink` wires nothing. `HasUnit` is dispatched by the other
/// macro, also for `Pens`, whose variant holds `Pen` behind an associated type, and `HasPlain` by
/// none.
const ITEMS: &str = "use cgp::core::component::{UseContext, UseDelegate};\n\
                     #[cgp_component(Summarizer)]\n\
                     #[derive_dispatch]\n\
                     #[derive_delegate(UseDelegate<T>)]\n\
                     #[prefix(@shop in ShopNs)]\n\
                     pub trait CanSummarize<T> { type Summary; fn summarize(&self, #[dispatch] value: &T) -> Self::Summary; }\n\
                     cgp_namespace! { new ShopNs {} }\n\
                     pub struct Pen;\n\
                     pub struct Ink;\n\
                     #[cgp_impl(new SummarizePen)]\n\
                     impl Summarizer<Pen> { type Summary = u32; fn summarize(&self, _value: &Pen) -> u32 { 1 } }\n\
                     pub struct App;\n\
                     delegate_components! { App { open SummarizerComponent; @SummarizerComponent.Pen: SummarizePen } }\n\
                     pub struct Joined;\n\
                     delegate_components! { Joined { namespace ShopNs; @shop.SummarizerComponent.Pen: SummarizePen } }\n\
                     delegate_components! { new Bundle { SummarizerComponent: SummarizePen } }\n\
                     pub struct Bundled;\n\
                     delegate_components! { Bundled { open SummarizerComponent; @SummarizerComponent.Pen: Bundle } }\n\
                     pub struct Looped;\n\
                     delegate_components! { Looped { open SummarizerComponent; @SummarizerComponent.Pen: UseContext } }\n\
                     pub struct Tabled;\n\
                     delegate_components! { Tabled { SummarizerComponent: UseDelegate<new PenTable { Pen: SummarizePen }> } }\n\
                     pub struct Direct;\n\
                     impl CanSummarize<Pen> for Direct { type Summary = u32; fn summarize(&self, _value: &Pen) -> u32 { 1 } }\n\
                     #[cgp_auto_dispatch]\n\
                     pub trait HasUnit { type Unit; fn unit(&self) -> Self::Unit; }\n\
                     impl HasUnit for Pen { type Unit = u32; fn unit(&self) -> u32 { 1 } }\n\
                     #[derive(CgpData)]\n\
                     pub enum Pens { Pen(<App as HasTool>::Tool) }\n\
                     pub trait HasTool { type Tool; }\n\
                     impl HasTool for App { type Tool = Pen; }\n\
                     pub trait HasPlain { type Plain; }\n\
                     impl HasPlain for Pen { type Plain = u32; }";

/// The walk of `CanSummarize` at the variant `Pen`, without the types that follow its variants.
const SUMMARIZE: (&str, &str) = (
    "__CgpDispatchWalk__Summarizer__summarize",
    "Enum! { Pen(Pen) }",
);

/// The type, the kind, and the trait of what gives the associated type of `bound` below the step
/// `above`, each a trait with its types.
fn owner_of(
    bound: (&str, &str),
    above: (&str, &str),
) -> Option<(String, DispatchMismatchOwner, String)> {
    let alias = format!("Subject = (({},), ({},))", bound.1, above.1);
    let mut found = None;
    with_subject(ITEMS, &alias, |cx, tuple, _| {
        let parts = tuple.tuple_fields();
        let bound = obligation(cx, bound.0, parts[0].tuple_fields());
        let above = obligation(cx, above.0, parts[1].tuple_fields());
        found = cx.dispatched_owner(bound, above).map(|found| {
            (
                with_forced_trimmed_paths!(found.owner.to_string()),
                found.kind,
                cx.tcx.item_name(found.trait_did).to_string(),
            )
        });
    });
    found
}

/// The same for the bound `Summarizer` of `provider` for `Pen` on `context`.
fn summarizer_of(provider: &str, context: &str) -> Option<(String, DispatchMismatchOwner, String)> {
    let types = format!("{provider}, {context}, Pen");
    let above = format!("{}, {context}, UseContext, Pen, u32", SUMMARIZE.1);
    owner_of(("Summarizer", &types), (SUMMARIZE.0, &above))
}

/// An owner of the kind `kind` that implements the trait `name`.
fn owner(
    ty: &str,
    kind: DispatchMismatchOwner,
    name: &str,
) -> Option<(String, DispatchMismatchOwner, String)> {
    Some((ty.to_owned(), kind, name.to_owned()))
}

// Property: the provider that the context wires for the payload gives the type, through `open`, a
//   namespace, an aggregate provider, and a `UseDelegate` table.
#[test]
fn a_wired_provider_gives_the_type() {
    let provider = owner(
        "SummarizePen",
        DispatchMismatchOwner::Provider,
        "Summarizer",
    );
    for context in ["App", "Joined", "Bundled", "Tabled"] {
        assert_eq!(
            summarizer_of("UseContext", context),
            provider,
            "on `{context}`"
        );
    }
}

// Property: a context with an impl of the consumer trait gives the type itself.
#[test]
fn an_impl_of_the_consumer_trait_gives_the_type() {
    let expected = owner("Direct", DispatchMismatchOwner::PayloadImpl, "CanSummarize");
    assert_eq!(summarizer_of("UseContext", "Direct"), expected);
}

// Property: another inner provider than `UseContext` gives the type itself.
#[test]
fn a_named_inner_provider_gives_the_type() {
    let expected = owner(
        "SummarizePen",
        DispatchMismatchOwner::Provider,
        "Summarizer",
    );
    assert_eq!(summarizer_of("SummarizePen", "App"), expected);
}

// Property: a search on a context without an entry for the payload finds nothing.
#[test]
fn a_search_without_an_entry_finds_nothing() {
    assert_eq!(summarizer_of("UseContext", "Ink"), None);
}

// Concern: a payload that is wired back to the context has a search without an end, which could
//   also name `UseContext`, the provider that it is wired to.
// Handled: the search ends without an owner where it is at the bound that it started from.
#[test]
fn a_search_through_a_cycle_ends() {
    assert_eq!(summarizer_of("UseContext", "Looped"), None);
}

// Property: the payload's impl of a trait that `#[cgp_auto_dispatch]` dispatches gives the type,
//   and that of an ordinary trait does not.
#[test]
fn a_payload_gives_the_type_of_a_dispatched_trait() {
    let above = (
        "__CgpDispatchWalk__HasUnit__unit",
        "Enum! { Pen(Pen) }, Pen, u32",
    );
    let expected = owner("Pen", DispatchMismatchOwner::PayloadImpl, "HasUnit");
    assert_eq!(owner_of(("HasUnit", "Pen"), above), expected);
    assert_eq!(owner_of(("HasPlain", "Pen"), above), None);
}

// Property: a payload that is a dispatched enum itself gives the type by its own first payload.
#[test]
fn the_payload_of_an_inner_enum_gives_the_type() {
    let above = (
        "__CgpDispatchWalk__HasUnit__unit",
        "Enum! { Pens(Pens) }, Pens, u32",
    );
    let expected = owner("Pen", DispatchMismatchOwner::PayloadImpl, "HasUnit");
    assert_eq!(owner_of(("HasUnit", "Pens"), above), expected);
}

// Property: nothing gives the type below a trait that is no walk.
#[test]
fn nothing_is_dispatched_below_another_trait() {
    assert_eq!(owner_of(("HasUnit", "Pen"), ("HasPlain", "Pen")), None);
}
