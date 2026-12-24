//! What the compiler's context answers about a requirement on a field, over structs that the
//! compiler built.

use cargo_cgp_driver::resolve::query::RustcFactTypes;
use cargo_cgp_facts::{
    CanDecodeSymbol as _, CanFindSimilarField as _, CanReadFieldBound as _, FieldBound,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self};

use crate::driver::causes::obligation;
use crate::driver::subject::{trait_named, with_subject};

/// `Lent` is a struct with a lifetime.
const SHOP: &str = "use cgp::core::field::traits::{HasField, HasFieldMut};\n\
                    pub struct Lent<'a> { pub text: &'a str }";

// Property: a bound on `HasField` gives its trait, its type without its lifetimes, and its tag,
//   which need not be a name. CGP's `HasFieldMut` gives none.
#[test]
fn only_a_bound_on_has_field_is_read() {
    let alias = "Subject = (Lent<'static>, Symbol!(\"text\"), u8)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let [owner, tag, byte] = tuple.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        for tag in [tag, byte] {
            let expected = FieldBound::<RustcFactTypes<'_>> {
                trait_did: trait_named(cx.tcx, "HasField"),
                owner: cx.tcx.erase_and_anonymize_regions(owner),
                tag,
            };
            let found = cx.field_bound(obligation(cx, "HasField", &[owner, tag]));
            assert_eq!(found, Some(expected));
        }
        assert_eq!(cx.decode_symbol(tag).as_deref(), Some("text"));
        let other = obligation(cx, "HasFieldMut", &[owner, tag]);
        assert_eq!(cx.field_bound(other), None);
    });
}

// Property: a trait of the program that has the name `HasField` is no requirement on a field.
#[test]
fn a_programs_own_trait_of_the_name_is_not_read() {
    let items = "pub trait HasField<Tag> {}";
    with_subject(items, "Subject = (u8, u16)", |cx, tuple, _| {
        let own = cx
            .tcx
            .all_traits_including_private()
            .find(|&found| found.is_local() && cx.tcx.item_name(found).as_str() == "HasField")
            .expect("the program declares the trait");
        let bound = ty::TraitRef::new(cx.tcx, own, tuple.tuple_fields());
        assert_eq!(cx.field_bound(bound), None);
    });
}

// Property: a similar field is the closest that a struct declares by name, and the first of two
//   that are as close. A field of the name itself is none, and neither is one of a tuple struct or
//   of an enum's variant.
#[test]
fn only_a_named_field_of_a_struct_is_similar() {
    let items = "pub struct App { pub names: u8, pub name: u8, pub nama: u8, pub size: u8 }\n\
                 pub struct Pair(pub u8, pub u8);\n\
                 pub enum Side { Only { name: u8 } }";
    for (owner, name, expected) in [
        ("App", "NAME", Some("name")),
        ("App", "namee", Some("names")),
        ("App", "size", None),
        ("App", "height", None),
        ("Pair", "2", None),
        ("Side", "nama", None),
        ("u8", "nama", None),
    ] {
        with_subject(items, &format!("Subject = {owner}"), |cx, ty, _| {
            let found = with_forced_trimmed_paths!(cx.similar_field(ty, name));
            assert_eq!(found.as_deref(), expected, "`{name}` on `{owner}`");
        });
    }
}
