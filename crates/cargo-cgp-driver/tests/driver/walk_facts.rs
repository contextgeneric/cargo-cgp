//! What the compiler's context answers to the questions that the walk alone asks.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_walk::{
    CanRecognizeFieldAccess as _, CanRecognizeProviderCheck as _, CanRecognizeTableLookup as _,
};
use rustc_span::def_id::DefId;

use crate::driver::subject::with_subject;

/// Check that `recognize` takes exactly those traits of CGP that `names` holds, among the traits of
/// its machinery and traits of the same names that the program declares.
fn check_recognized(names: &[&str], recognize: impl Fn(RustcCx<'_, '_>, DefId) -> bool + Sync) {
    let all = [
        "DelegateComponent",
        "CanUseComponent",
        "IsProviderFor",
        "HasField",
        "HasFieldMut",
        "HasFields",
    ];
    let own = all.map(|name| format!("pub trait {name} {{}}")).join(" ");
    with_subject(
        &format!("pub mod own {{ {own} }}"),
        "Subject = u8",
        |cx, _, _| {
            for name in all {
                let traits: Vec<_> = cx
                    .tcx
                    .all_traits_including_private()
                    .filter(|&trait_did| cx.tcx.item_name(trait_did).as_str() == name)
                    .collect();
                assert_eq!(traits.len(), 2, "`{name}` of CGP and of the program");
                for trait_did in traits {
                    let expected = !trait_did.is_local() && names.contains(&name);
                    assert_eq!(recognize(cx, trait_did), expected, "{trait_did:?}");
                }
            }
        },
    );
}

// Property: each part of the machinery is recognized by its definition, and no trait of the same
//   name is taken for it.
#[test]
fn a_trait_of_the_machinery_is_known_by_its_definition() {
    check_recognized(&["DelegateComponent"], |cx, trait_did| {
        cx.is_table_lookup(trait_did)
    });
    check_recognized(&["CanUseComponent", "IsProviderFor"], |cx, trait_did| {
        cx.is_provider_check(trait_did)
    });
    check_recognized(&["HasField"], |cx, trait_did| cx.is_field_access(trait_did));
}
