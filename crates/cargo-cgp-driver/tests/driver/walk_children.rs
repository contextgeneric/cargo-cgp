//! What the compiler answers where a path of the walk ends: the entry that would answer a look-up.
//! The tests of `cargo-cgp-walk` hold the rules by which the walk asks.

use cargo_cgp_walk::CanFindMissingWiring as _;
use rustc_middle::ty::{BottomUpFolder, Ty, TyCtxt, TypeFoldable as _};

use crate::driver::subject::with_subject;
use crate::driver::walked::{clause, unknown};

/// `App` looks its types up by paths. A `Both` stands for an entry over every type, and a `Held`
/// for one type alone.
const SHOP: &str = "\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    #[cgp_auto_getter]\n\
    pub trait HasName { fn name(&self) -> &str; }\n\
    pub struct Both<T>(pub T);\n\
    pub struct Held;\n\
    #[cgp_impl(new ShowBoth)]\n\
    impl<T> Shower<Both<T>> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowHeld)]\n\
    impl Shower<Held> { fn show(&self) {} }\n\
    pub struct App;\n\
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
        }\n\
    }";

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
