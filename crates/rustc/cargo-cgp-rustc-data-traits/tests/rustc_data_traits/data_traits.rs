//! The questions on the traits of extensible data, answered by the compiler's context.

use cargo_cgp_facts::{CanNameDataDerive as _, CanRecognizeDataTrait as _};
use cargo_cgp_rustc_data_traits::{is_data_list_recursion, is_data_operation};
use cargo_cgp_rustc_testing::bound_on;
use rustc_middle::ty::{self, Upcast as _};

use crate::rustc_data_traits::support::{trait_named, with_subject};

// Property: a trait of CGP's extensible data counts, a field access and a cast included, and no
//   other does, a program's own of the same name included. Each has the one derive that implements
//   it, if a derive alone does.
#[test]
fn a_data_trait_is_known_with_its_derive() {
    let items = "pub mod own { pub trait HasBuilder {} }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, is_data, derive) in [
            ("HasFields", true, Some("HasFields")),
            ("HasExtractorRef", true, Some("ExtractField")),
            ("IntoBuilder", true, Some("BuildField")),
            ("FromVariant", true, Some("FromVariant")),
            ("CanUpcast", true, None),
            ("HasField", true, None),
            ("DelegateComponent", false, None),
            ("Clone", false, None),
        ] {
            let trait_did = trait_named(cx.tcx, name);
            assert_eq!(cx.is_data_trait(trait_did), is_data, "`{name}`");
            assert_eq!(cx.data_derive(trait_did), derive, "the derive of `{name}`");
        }
        let own = cx
            .tcx
            .all_traits_including_private()
            .find(|&did| did.is_local() && cx.tcx.item_name(did).as_str() == "HasBuilder")
            .expect("the source declares a `HasBuilder`");
        assert!(!cx.is_data_trait(own));
        assert_eq!(cx.data_derive(own), None);
    });
}

// Property: an operation is a data trait that works on a whole record or enum, and not one that
//   reads or writes one field.
#[test]
fn a_field_access_is_no_operation() {
    let items = "use cgp::core::field::traits::HasFieldMut;";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("BuildField", true),
            ("ExtractField", true),
            ("CanUpcast", true),
            ("HasField", false),
            ("HasFieldMut", false),
            ("Clone", false),
        ] {
            let trait_did = trait_named(cx.tcx, name);
            assert_eq!(is_data_operation(cx.tcx, trait_did), expected, "`{name}`");
        }
    });
}

// Property: a requirement goes on through a list when its trait is a data trait and its type a list
//   of CGP's, empty or not.
#[test]
fn only_a_data_trait_goes_on_through_a_list() {
    for (ty, is_list) in [
        ("Product![u8]", true),
        ("Product![]", true),
        ("Sum![u8]", true),
        ("Sum![]", true),
        ("Vec<u8>", false),
        ("u8", false),
    ] {
        with_subject("", &format!("Subject = {ty}"), |cx, ty_of_list, _| {
            for (name, is_data) in [("ToFields", true), ("Clone", false)] {
                let bound = bound_on(cx.tcx, name, [ty_of_list]);
                let required = ty::Binder::dummy(bound).upcast(cx.tcx);
                let found = is_data_list_recursion(cx.tcx, required);
                assert_eq!(found, is_list && is_data, "`{ty}: {name}`");
            }
        });
    }
}
