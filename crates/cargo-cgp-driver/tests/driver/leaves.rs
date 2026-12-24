//! The causes that no program of the UI suite shows, classified over types that the compiler built.

use cargo_cgp_bounds::AssocTypeMismatch;
use cargo_cgp_driver::resolve::classify::classify_leaf;
use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_facts::ProjectionMismatch;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_wiring::{MissingDispatchEntry, MissingWiring, MissingWiringFix};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty};

use crate::driver::subject::{trait_named, with_subject};

/// `Registry` has the form of a namespace and an entry for a component, but no table. `HasUnit` is
/// an ordinary trait with an associated type.
const SHOP: &str = "use cgp::core::component::DelegateComponent;\n\
                    #[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    #[cgp_component(Waver)]\n\
                    pub trait CanWave { fn wave(&self); }\n\
                    pub struct App;\n\
                    pub trait Registry { type Delegate; }\n\
                    impl Registry for GreeterComponent { type Delegate = App; }\n\
                    pub trait HasUnit { type Unit; }";

/// Check the cause of an unmet obligation on `App`: that the first of `types` implements the trait
/// `name` for the others.
fn check_leaf(name: &str, types: &str, expected: Leaf) {
    with_subject(
        SHOP,
        &format!("Subject = (App, ({types},))"),
        |cx, tuple, _| {
            let context = tuple.tuple_fields()[0];
            let types = tuple.tuple_fields()[1].tuple_fields();
            let leaf_ref = ty::TraitRef::new(cx.tcx, trait_named(cx.tcx, name), types.iter());
            let found = classify_leaf(cx, leaf_ref, context, None, None);
            assert_eq!(found, Some(expected));
        },
    );
}

// Property: a key that is no component's names itself, and no statement routes it.
#[test]
fn a_primitive_key_is_named_as_it_prints() {
    let cause = MissingWiring {
        component: "u8".to_owned(),
        owner: "App".to_owned(),
        fix: MissingWiringFix::default(),
    };
    check_leaf("DelegateComponent", "App, u8", Leaf::MissingWiring(cause));
}

// Property (assumed from the code): the last type of a namespace lookup is its table, so a lookup
//   in a namespace that takes no table names its key as the table too.
#[test]
fn a_namespace_without_a_table_names_the_key_twice() {
    let cause = MissingDispatchEntry {
        key: "WaverComponent".to_owned(),
        table: "WaverComponent".to_owned(),
    };
    check_leaf(
        "Registry",
        "WaverComponent",
        Leaf::MissingDispatchEntry(cause),
    );
}

// Property: an associated type that the compiler cannot reduce reads as `_`.
#[test]
fn an_associated_type_without_an_impl_reads_as_unknown() {
    with_subject(SHOP, "Subject = (App, String)", |cx, tuple, _| {
        let [context, expected] = tuple.tuple_fields()[..] else {
            panic!("the alias is a pair");
        };
        let trait_did = trait_named(cx.tcx, "HasUnit");
        let assoc_did = cx
            .tcx
            .associated_items(trait_did)
            .in_definition_order()
            .next()
            .expect("`HasUnit` has an item")
            .def_id;
        let trait_ref = ty::TraitRef::new(cx.tcx, trait_did, [context]);
        let mismatch = ProjectionMismatch::<RustcFactTypes<'_>> {
            trait_ref,
            trait_did,
            owner: context,
            assoc_did,
            alias: Ty::new_projection(cx.tcx, ty::IsRigid::No, assoc_did, [context]),
            expected,
        };
        let found =
            with_forced_trimmed_paths!(classify_leaf(cx, trait_ref, context, None, Some(mismatch)));
        let cause = AssocTypeMismatch {
            assoc: "Unit".to_owned(),
            trait_name: "HasUnit".to_owned(),
            owner: "App".to_owned(),
            expected: "String".to_owned(),
            expected_normalized: None,
            actual: "_".to_owned(),
            component: None,
            dispatch: None,
        };
        assert_eq!(found, Some(Leaf::AssocTypeMismatch(cause)));
    });
}
