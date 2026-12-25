//! What the compiler answers where a path of the walk ends: the associated type that keeps an impl
//! from applying, and the entry that would answer a look-up. The tests of `cargo-cgp-walk` hold the
//! rules by which the walk asks.

use cargo_cgp_walk::{CanFindMissingWiring as _, CanFindProjectionMismatch as _};
use rustc_middle::ty::{BottomUpFolder, Ty, TyCtxt, TypeFoldable as _, TypeVisitableExt as _};

use crate::driver::subject::with_subject;
use crate::driver::walked::{clause, unknown};

/// `App` looks its types up by paths. A `Both` stands for an entry over every type, and a `Held`
/// needs nothing that fails. The others need an associated type that is
/// another one: a `Settled` needs two, a `Priced` one beside a trait, and a `Weighed` one beside a
/// field of another type.
const SHOP: &str = "\
    use cgp::core::component::DelegateComponent;\n\
    use cgp::core::field::traits::HasField;\n\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    #[cgp_auto_getter]\n\
    pub trait HasName { fn name(&self) -> &str; }\n\
    pub trait IsPriced {}\n\
    pub trait HasUnit { type Unit; }\n\
    impl<T> HasUnit for T { type Unit = u16; }\n\
    pub trait HasRate { type Rate; }\n\
    impl<T> HasRate for T { type Rate = u32; }\n\
    pub struct Settled;\n\
    pub struct Priced;\n\
    pub struct Weighed;\n\
    #[cgp_impl(new ShowSettled)]\n\
    impl Shower<Settled> where Self: HasUnit<Unit = u8> + HasRate<Rate = u8> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowPriced)]\n\
    impl Shower<Priced> where Self: HasUnit<Unit = u8> + IsPriced { fn show(&self) {} }\n\
    #[cgp_impl(new ShowWeighed)]\n\
    impl Shower<Weighed>\n\
    where Self: HasUnit<Unit = u8> + HasField<Symbol!(\"size\"), Value = u8> { fn show(&self) {} }\n\
    pub struct Both<T>(pub T);\n\
    pub struct Held;\n\
    #[cgp_impl(new ShowBoth)]\n\
    impl<T> Shower<Both<T>> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowHeld)]\n\
    impl Shower<Held> { fn show(&self) {} }\n\
    #[derive(HasField)]\n\
    pub struct App { pub size: u16 }\n\
    pub struct Plain;\n\
    pub type Route<T> = Path!(@ShowerComponent.T);\n\
    pub type Unwired = Path!(@ShowerComponent.Plain);\n\
    pub type Other<T> = Path!(@Plain.T);\n\
    pub type OtherPrefix = Path!(@Plain);\n\
    delegate_components! {\n\
        App {\n\
            open ShowerComponent;\n\
            @ShowerComponent.<T> Both<T>: ShowBoth,\n\
            @ShowerComponent.Held: ShowHeld,\n\
            @ShowerComponent.Settled: ShowSettled,\n\
            @ShowerComponent.Priced: ShowPriced,\n\
            @ShowerComponent.Weighed: ShowWeighed,\n\
        }\n\
    }";

// Property: the associated type of a provider's impl that is another one is found whether the
//   traits that the impl asks for are there or not. The type of a field comes before the first that
//   the program wrote. A provider whose types are all right has none, and neither has a type
//   without an impl.
#[test]
fn an_associated_type_of_another_type_is_found_by_the_impl() {
    let unit = Some(("HasUnit", "Unit"));
    for (provider, shown, expected) in [
        ("ShowSettled", "Settled", unit),
        ("ShowPriced", "Priced", unit),
        ("ShowWeighed", "Weighed", Some(("HasField", "Value"))),
        ("ShowHeld", "Held", None),
        ("ShowHeld", "Settled", None),
        ("Plain", "Held", None),
    ] {
        let subject = format!("Subject = ({provider}, App, {shown}, u8)");
        with_subject(SHOP, &subject, |cx, tuple, _| {
            let types = tuple.tuple_fields();
            let found = cx.projection_mismatch(clause(cx, "Shower", &types[..3]));
            let named = found.map(|found| {
                assert_eq!((found.owner, found.expected), (types[1], types[3]));
                assert_eq!(found.trait_ref.def_id, found.trait_did);
                [found.trait_did, found.assoc_did].map(|item| cx.tcx.item_name(item).to_string())
            });
            let expected = expected.map(|(name, assoc)| [name.to_owned(), assoc.to_owned()]);
            assert_eq!(named, expected, "`{provider}` of `{shown}`");
        });
    }
}

// Property: a mismatch of a requirement over every lifetime keeps that lifetime, and one of another
//   requirement keeps none.
#[test]
fn a_mismatch_over_every_lifetime_keeps_the_lifetime() {
    let items = "pub trait HasPart<K> { type Part; }\n\
                 impl<'a, T> HasPart<&'a str> for T { type Part = u16; }\n\
                 pub trait IsWhole {}\n\
                 impl<T> IsWhole for T where T: for<'a> HasPart<&'a str, Part = u8> {}\n\
                 pub trait IsHalf {}\n\
                 impl<T> IsHalf for T where T: HasPart<&'static str, Part = u8> {}";
    with_subject(items, "Subject = (u32,)", |cx, tuple, _| {
        for (name, keeps) in [("IsWhole", true), ("IsHalf", false)] {
            let found = cx.projection_mismatch(clause(cx, name, tuple.tuple_fields()));
            let bound = found.expect("a mismatch").trait_ref;
            assert_eq!(bound.has_escaping_bound_vars(), keeps, "`{name}`: {bound}");
        }
    });
}

/// `ty` with each `u8` in it replaced by `other`.
fn replace_u8<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, other: Ty<'tcx>) -> Ty<'tcx> {
    ty.fold_with(&mut BottomUpFolder {
        tcx,
        ty_op: |inner| if inner == tcx.types.u8 { other } else { inner },
        lt_op: |lifetime| lifetime,
        ct_op: |constant| constant,
    })
}

// Property: a look-up that `App` misses names its key. When the call leaves the end of a path open,
//   as a whole or inside a type, the path ends before it, unless an entry could answer the look-up
//   for some type. No other requirement is such a look-up.
#[test]
fn a_missing_look_up_names_what_an_entry_could_have() {
    let subject =
        "Subject = (App, Held, Unwired, Route<u8>, Other<u8>, Other<Vec<u8>>, OtherPrefix)";
    with_subject(SHOP, subject, |cx, tuple, _| {
        let [app, plain, unwired, route, other, inside, prefix] = tuple.tuple_fields()[..] else {
            panic!("the alias has seven types");
        };
        let open = |path| replace_u8(cx.tcx, path, unknown(cx.tcx));
        let look_up = |owner, key| clause(cx, "DelegateComponent", &[owner, key]);
        for (key, named) in [
            (plain, plain),
            (unwired, unwired),
            (open(route), open(route)),
            (open(other), prefix),
            (open(inside), prefix),
        ] {
            let found = cx.missing_context_wiring(look_up(app, key), app);
            assert_eq!(found, Some(look_up(app, named)), "{key}");
        }
        for node in [look_up(plain, unwired), clause(cx, "HasName", &[app])] {
            assert_eq!(cx.missing_context_wiring(node, app), None, "{node}");
        }
    });
}
