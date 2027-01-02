//! The type that a program writes, lowered without the compiler's own lowering.

use cargo_cgp_rustc_exprs::lower_hir_ty;
use cargo_cgp_rustc_testing::with_subject;

/// Check whether the written `ty` is lowered, and that it is then the type that the compiler gives
/// it, apart from the lifetimes.
fn check_lowered(ty: &str, is_lowered: bool) {
    let items = "pub type List<T> = Vec<T>;\n\
                 pub struct Pair<A, B = u8>(pub A, pub B);\n\
                 pub struct Row<const N: usize>;\n\
                 pub const SIZE: usize = 2;";
    with_subject(items, &format!("Subject = {ty}"), |tcx, compiled, alias| {
        let item = tcx.hir_expect_item(alias.expect_local());
        let rustc_hir::ItemKind::TyAlias(_, _, written) = item.kind else {
            panic!("the subject is an alias");
        };
        let lowered = lower_hir_ty(tcx, written);
        assert_eq!(lowered.is_some(), is_lowered, "`{ty}`");
        if let Some(lowered) = lowered {
            assert_eq!(lowered, tcx.erase_and_anonymize_regions(compiled), "`{ty}`");
        }
    });
}

// Property: a type of a common form is lowered to what the compiler makes of it, with the default
//   of a parameter that it leaves out and with a literal constant.
#[test]
fn a_common_type_is_lowered_as_the_compiler_does() {
    for ty in [
        "u8",
        "str",
        "Vec<String>",
        "(u8, Option<bool>)",
        "&'static mut u8",
        "&'static [u8]",
        "List<u8>",
        "Pair<u8>",
        "Pair<u8, bool>",
        "Row<3>",
        "Symbol!(\"name\")",
    ] {
        check_lowered(ty, true);
    }
}

// Property: any other form is declined, also inside a common one.
#[test]
fn another_type_is_declined() {
    for ty in [
        "[u8; 3]",
        "fn(u8) -> u8",
        "Box<dyn Send>",
        "<Vec<u8> as IntoIterator>::Item",
        "Row<SIZE>",
        "Vec<[u8; 3]>",
    ] {
        check_lowered(ty, false);
    }
}
