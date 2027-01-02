//! The requirement that a call makes of its trait.

use cargo_cgp_rustc_call_seeds::{CallForm, receiver_context, seed_from_call};
use cargo_cgp_rustc_testing::trait_named;
use rustc_middle::ty::TypeVisitableExt as _;

use crate::rustc_call_seeds::support::{call_of, with_program};

/// Calls whose arguments say one parameter of the trait, both, or none.
const CALLS: &str = "
    pub struct App;
    pub trait CanMap<'a, From, To> { fn map(&self, from: &'a From, to: To) -> To; }
    pub trait HasSize<const SIZE: usize> { fn size(&self); }
    pub fn all(app: &App, open: impl Fn() -> u16) {
        app.map(&1u8, 2u16);
        app.size();
        app.other(&1u8, open());
        app.path(app, &1u8, 2u16);
    }
";

// Property: each argument fixes the parameters that its declared type names. One that is not read
//   leaves a placeholder. In a path's call, the arguments begin with the value of `self`.
#[test]
fn the_arguments_fix_the_parameters_of_the_trait() {
    with_program(CALLS, |tcx| {
        let can_map = trait_named(tcx, "CanMap");
        let map = tcx.associated_item_def_ids(can_map)[0];
        for (call, form, is_open) in [
            ("map", CallForm::Method, false),
            ("map", CallForm::DataMethod, false),
            ("other", CallForm::Method, true),
            ("path", CallForm::Path, false),
        ] {
            let (_, args) = call_of(tcx, call);
            let (receiver, _) = call_of(tcx, "map");
            let app = receiver_context(tcx, receiver).expect("a context");
            let seed = seed_from_call(tcx, app, can_map, map, args, form).expect("a requirement");
            let bound = seed.skip_binder().trait_ref;
            assert_eq!((bound.def_id, bound.self_ty()), (can_map, app));
            let types: Vec<_> = bound.args.types().skip(1).collect();
            assert_eq!(types[0], tcx.types.u8, "`{call}`");
            assert_eq!(types[1].has_placeholders(), is_open, "`{call}`");
            assert!(is_open || types[1] == tcx.types.u16, "`{call}`");
            assert!(!seed.has_free_regions(), "every lifetime is erased");
        }
    });
}

// Property: a trait with a constant among its parameters gives no requirement.
#[test]
fn a_constant_parameter_gives_no_requirement() {
    with_program(CALLS, |tcx| {
        let has_size = trait_named(tcx, "HasSize");
        let size = tcx.associated_item_def_ids(has_size)[0];
        let (receiver, args) = call_of(tcx, "size");
        let app = receiver_context(tcx, receiver).expect("a context");
        let seed = seed_from_call(tcx, app, has_size, size, args, CallForm::Method);
        assert_eq!(seed, None);
    });
}
