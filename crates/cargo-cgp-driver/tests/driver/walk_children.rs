//! What a node of the walk goes into, and what it ends in.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::pred_fingerprint;
use cargo_cgp_driver::resolve::walk::{
    CanFindMissingWiring as _, CanSelectChildren as _, CanWalk as _, NodeStep,
};
use cargo_cgp_walk::CanFindProjectionMismatch as _;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{
    self, BottomUpFolder, Ty, TyCtxt, TypeFoldable as _, TypeVisitableExt as _,
};

use crate::driver::subject::with_subject;
use crate::driver::walked::{clause, paths, unknown, walk};

/// `App` looks its types up by paths. A `Both` needs a trait of the type that it is over and the
/// name of `App`, and a `Held` needs nothing that fails. The others need an associated type that is
/// another one: a `Settled` needs two, a `Priced` one beside a trait, and a `Weighed` one beside a
/// field of another type.
const SHOP: &str = "\
    use cgp::core::component::DelegateComponent;\n\
    use cgp::core::field::traits::{HasBuilder, HasExtractor, HasField};\n\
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
    pub struct Measured<T>(pub T);\n\
    #[cgp_impl(new ShowMeasured)]\n\
    impl<T> Shower<Measured<T>> where T: HasUnit<Unit = u8> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowBoth)]\n\
    #[uses(HasName)]\n\
    impl<T> Shower<Both<T>> where T: IsPriced { fn show(&self) {} }\n\
    #[cgp_impl(new ShowHeld)]\n\
    impl Shower<Held> { fn show(&self) {} }\n\
    #[derive(HasField)]\n\
    pub struct App { pub size: u16 }\n\
    pub struct Plain;\n\
    pub enum Kind { One }\n\
    pub type Route<T> = Path!(@ShowerComponent.T);\n\
    pub type Unwired = Path!(@ShowerComponent.Plain);\n\
    pub type Other<T> = Path!(@Plain.T);\n\
    pub type OtherPrefix = Path!(@Plain);\n\
    delegate_components! {\n\
        App {\n\
            open ShowerComponent;\n\
            @ShowerComponent.<T> Both<T>: ShowBoth,\n\
            @ShowerComponent.Held: ShowHeld,\n\
            @ShowerComponent.<T> Measured<T>: ShowMeasured,\n\
            @ShowerComponent.Settled: ShowSettled,\n\
            @ShowerComponent.Priced: ShowPriced,\n\
            @ShowerComponent.Weighed: ShowWeighed,\n\
        }\n\
    }";

// Property: a requirement that holds leads to no cause, and the walk of it is complete.
#[test]
fn a_requirement_that_holds_has_no_cause() {
    let walked = walk(SHOP, "CanShow", "App, Held");
    assert_eq!(walked.paths, Vec::<Vec<String>>::new());
    assert!(!walked.incomplete && walked.cached, "{walked:?}");
}

// Property: an associated type of another type is the cause only when every trait that the provider
//   asks for is there. Among several, the type of a field comes first, and then the first written.
#[test]
fn a_missing_trait_comes_before_another_associated_type() {
    let unit = "associated type `Unit` of `HasUnit` on `App` is `u16`, but `u8` is required";
    let priced = "the trait bound `App: IsPriced` is not satisfied";
    let size = "field `size` on `App` has type `u16`, but `u8` is required";
    for (types, cause) in [
        ("App, Settled", unit),
        ("App, Priced", priced),
        ("App, Weighed", size),
    ] {
        let walked = walk(SHOP, "CanShow", types);
        let causes: Vec<_> = walked.paths.iter().filter_map(|path| path.last()).collect();
        assert_eq!(causes, [cause], "{types}");
    }
}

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

// Property: a result that ends in an associated type went through the obligation of that type, so
//   it is not used again below that one.
#[test]
fn a_mismatch_went_through_the_obligation_of_its_type() {
    with_subject(SHOP, "Subject = (App, Settled)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let provider = clause(cx, "CanShow", types);
        let result = cx.resolve_node(provider, None, types[0], &[], 0);
        let went_through = |bound| result.reachable.contains(&pred_fingerprint(cx.tcx, bound));
        assert!(went_through(clause(cx, "HasUnit", &[types[0]])));
        assert!(!went_through(clause(cx, "HasRate", &[types[0]])));
    });
}

// Property: a cause on a type that the call leaves open is left out, and the causes beside it stay.
#[test]
fn a_cause_on_an_open_type_is_left_out() {
    let subject = "Subject = (App, Both<u8>, Measured<u8>)";
    with_subject(SHOP, subject, |cx, tuple, _| {
        let [app, both, measured] = tuple.tuple_fields()[..] else {
            panic!("the alias is a triple");
        };
        let name = "missing field `name` on `App`";
        let priced = "the trait bound `u8: IsPriced` is not satisfied";
        let unit = "associated type `Unit` of `HasUnit` on `u8` is `u16`, but `u8` is required";
        let open = |ty| replace_u8(cx.tcx, ty, unknown(cx.tcx));
        for (shown, causes) in [
            (both, vec![name, priced]),
            (open(both), vec![name]),
            (measured, vec![unit]),
            (open(measured), vec![]),
        ] {
            let seed = clause(cx, "CanShow", &[app, shown]);
            let found = with_forced_trimmed_paths!(cx.resolve_node(seed, None, app, &[], 0));
            let found = paths(&found);
            let mut last: Vec<_> = found.iter().filter_map(|path| path.last()).collect();
            last.sort();
            assert_eq!(last, causes, "{shown}");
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

/// Run `check` with the trait and the types of each of `bounds`, as obligations, after `App`.
fn with_bounds(
    bounds: &[(&str, &str)],
    check: impl for<'a, 'tcx> FnOnce(RustcCx<'a, 'tcx>, Ty<'tcx>, Vec<ty::PolyTraitClause<'tcx>>) + Send,
) {
    let types: Vec<_> = bounds
        .iter()
        .map(|(_, types)| format!("({types},)"))
        .collect();
    let subject = format!("Subject = (App, ({},))", types.join(", "));
    with_subject(SHOP, &subject, |cx, tuple, _| {
        let [app, types] = tuple.tuple_fields()[..] else {
            panic!("the alias is a pair");
        };
        let nodes = std::iter::zip(bounds, types.tuple_fields())
            .map(|((name, _), types)| clause(cx, name, types.tuple_fields()))
            .collect();
        check(cx, app, nodes);
    });
}

// Property: a requirement on another type leads on to the same trait, and to what belongs to the
//   context. A provider for another context, a data trait, and any other bound are not followed. A
//   requirement that leads to none of the first kinds is itself the cause.
#[test]
fn a_requirement_on_another_type_leads_to_the_context_alone() {
    let bounds = [
        ("IsPriced", "Plain"),
        ("IsPriced", "Kind"),
        ("HasName", "App"),
        ("Shower", "ShowHeld, App, Held"),
        ("Shower", "ShowHeld, (), Held"),
        ("HasBuilder", "Plain"),
        ("Clone", "Plain"),
    ];
    with_bounds(&bounds, |cx, app, nodes| {
        let node = nodes[0];
        let print = pred_fingerprint(cx.tcx, node);
        let step = cx.followable_children(node, None, app, print, nodes[1..].to_vec());
        let NodeStep::<RustcCx<'_, '_>>::Descend(followed) = step else {
            panic!("some requirement is followed");
        };
        assert_eq!(followed, nodes[1..4]);
        let step = cx.followable_children(node, None, app, print, nodes[4..].to_vec());
        let NodeStep::<RustcCx<'_, '_>>::Terminal(end) = step else {
            panic!("no requirement is followed");
        };
        let cause = "the trait bound `Plain: IsPriced` is not satisfied";
        assert_eq!(paths(&end)[0].last().expect("a cause"), cause);
    });
}

// Property: an impl is of no use to a type exactly when it asks that type itself for a data trait
//   whose derive the type cannot have.
#[test]
fn an_impl_is_of_no_use_where_no_derive_applies() {
    let bounds = [
        ("HasExtractor", "Plain"),
        ("HasBuilder", "Plain"),
        ("HasExtractor", "Kind"),
        ("HasBuilder", "Kind"),
        ("Clone", "Plain"),
    ];
    with_bounds(&bounds, |cx, _, nodes| {
        let [plain, kind] = [0, 2].map(|at: usize| nodes[at].skip_binder().self_ty());
        let useless = |ty, bounds: &[_]| cx.needs_underivable_data_trait(ty, bounds);
        for (at, on_plain, on_kind) in [
            (0, true, false),
            (1, false, false),
            (2, false, false),
            (3, false, true),
            (4, false, false),
        ] {
            assert_eq!(useless(plain, &nodes[at..=at]), on_plain, "{}", nodes[at]);
            assert_eq!(useless(kind, &nodes[at..=at]), on_kind, "{}", nodes[at]);
        }
        assert!(useless(plain, &nodes), "one of several is enough");
        assert!(!useless(plain, &[]));
    });
}
