//! The trimming of a path whose end a call leaves open.

use cargo_cgp_rustc_spine::trim_unknown_path_tail;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, BottomUpFolder, Ty, TyCtxt, TypeFoldable as _};

use crate::rustc_spine::support::with_subject;

/// `ty` with a placeholder, which stands for what a call leaves open, for each `u8` in it.
fn open_u8<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    let bound = ty::BoundVar::from_u32(0);
    let open = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, bound);
    let open = Ty::new_placeholder(tcx, open);
    ty.fold_with(&mut BottomUpFolder {
        tcx,
        ty_op: |inner| if inner == tcx.types.u8 { open } else { inner },
        lt_op: |lifetime| lifetime,
        ct_op: |constant| constant,
    })
}

// Property: a path loses the segments at its end that are open or hold an open type, and keeps an
//   open one before a settled one. A path that ends settled has nothing to trim, and neither has a
//   type that is no path or a path without an end.
#[test]
fn a_path_loses_its_open_end() {
    let items = "use cgp::core::base::types::PathCons;\n\
                 pub type Endless<T> = PathCons<String, PathCons<T, String>>;";
    for (ty, expected) in [
        ("Path!(@String.u8)", Some("Path!(@String)")),
        ("Path!(@String.Vec<u8>.u8)", Some("Path!(@String)")),
        ("Path!(@u8.String.u8)", Some("Path!(@u8.String)")),
        ("Path!(@u8)", Some("cgp::core::field::types::Nil")),
        ("Path!(@String)", None),
        ("Path!(@u8.String)", None),
        ("Endless<u8>", None),
        ("Vec<u8>", None),
    ] {
        let kept = expected.unwrap_or("()");
        with_subject(
            items,
            &format!("Subject = ({ty}, {kept})"),
            |cx, pair, _| {
                let [path, kept] = pair.tuple_fields()[..] else {
                    panic!("the subject is a pair");
                };
                let found = trim_unknown_path_tail(cx.tcx, open_u8(cx.tcx, path));
                let expected = expected.map(|_| open_u8(cx.tcx, kept));
                let shown = with_forced_trimmed_paths!(format!("{found:?}"));
                assert_eq!(found, expected, "`{ty}` gives {shown}");
            },
        );
    }
}
