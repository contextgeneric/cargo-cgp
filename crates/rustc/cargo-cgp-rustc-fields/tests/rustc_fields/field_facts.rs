//! What the compiler's context answers about a requirement on a field and about the fields of a
//! type, over structs that the compiler built.

use cargo_cgp_facts::{
    CanDecodeSymbol as _, CanFindSimilarField as _, CanReadFieldBound as _,
    CanResolveProjection as _, FieldBound,
};
use cargo_cgp_fields::{
    CanFindDeclaredField as _, CanFindFieldOwner as _, CanNameTupleIndex as _,
    CanReadDerefTarget as _, CanReadFieldType as _, CanReadRequiredFieldType as _,
    CanRecognizeNamedFields as _,
};
use cargo_cgp_rustc_handle::RustcFactTypes;
use rustc_middle::ty;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_fields::support::{obligation, trait_named, with_subject};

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
    let items = "pub struct App { pub names: u8, pub name: u8, pub nama: u8, pub size: u8,\n\
                 pub usernam: u8, pub username: u8 }\n\
                 pub struct Pair(pub u8, pub u8);\n\
                 pub enum Side { Only { name: u8 } }";
    for (owner, name, expected) in [
        ("App", "NAME", Some("name")),
        ("App", "namee", Some("names")),
        ("App", "userName", Some("username")),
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

/// Types of every kind that can hold a field, or seem to. `Lent` has a lifetime, `Ours` a field
/// whose type is an associated type, and `Building` is a builder of `Whole`.
const KINDS: &str = "use core::ops::Deref;\n\
                     use cgp::core::field::traits::HasBuilder;\n\
                     pub struct App<T> { pub name: T }\n\
                     pub struct Empty {}\n\
                     pub struct Unit;\n\
                     pub struct Pair(pub u8, pub u16);\n\
                     pub enum Side { Only { name: u8 } }\n\
                     pub union Bits { pub name: u8, pub wide: u16 }\n\
                     pub struct Lent<'a> { pub name: &'a str }\n\
                     pub trait HasItem { type Item; }\n\
                     impl HasItem for u8 { type Item = u16; }\n\
                     pub struct Ours { pub name: <u8 as HasItem>::Item }\n\
                     #[derive(CgpData)]\n\
                     pub struct Whole { pub name: u8 }\n\
                     pub type Building = <Whole as HasBuilder>::Builder;\n\
                     impl Deref for Unit { type Target = Lent<'static>; fn deref(&self) -> &Lent<'static> { &Lent { name: \"\" } } }\n\
                     impl Deref for Empty { type Target = <u8 as HasItem>::Item; fn deref(&self) -> &u16 { &0 } }\n\
                     impl<T> Deref for App<T> { type Target = T; fn deref(&self) -> &T { &self.name } }\n\
                     pub struct Row<const N: usize>(pub Unit);\n\
                     impl<const N: usize> Deref for Row<N> { type Target = Unit; fn deref(&self) -> &Unit { &self.0 } }\n\
                     impl<'a> Deref for Lent<'a> { type Target = Unit; fn deref(&self) -> &Unit { &Unit } }";

// Property: only a struct declares a field by name, and only one with braces can gain another one.
//   The position of a tuple's field is no name.
#[test]
fn only_a_struct_with_braces_declares_named_fields() {
    for (ty, named, declares) in [
        ("App<u8>", true, true),
        ("Lent<'static>", true, true),
        ("Empty", true, false),
        ("Unit", false, false),
        ("Pair", false, false),
        ("Side", false, false),
        ("Bits", false, false),
        ("u8", false, false),
    ] {
        with_subject(KINDS, &format!("Subject = {ty}"), |cx, ty, _| {
            assert_eq!(cx.has_named_fields(ty), named, "`{ty}`");
            assert_eq!(cx.declares_field(ty, "name"), declares, "`{ty}`");
            assert!(!cx.declares_field(ty, "0"), "`{ty}`");
            assert!(!cx.declares_field(ty, "names"), "`{ty}`");
        });
    }
}

// Property: a field's type has the struct's arguments and no lifetime, and an associated type in it
//   stays as it is declared. A tuple's field goes by its position, and no other kind has one.
#[test]
fn a_field_has_the_type_that_its_struct_declares() {
    for (ty, name, expected) in [
        ("App<u16>", "name", Some("u16")),
        ("App<u16>", "names", None),
        ("Lent<'static>", "name", Some("&str")),
        ("Ours", "name", Some("<u8 as HasItem>::Item")),
        ("Pair", "1", Some("u16")),
        ("Pair", "2", None),
        ("Side", "name", None),
        ("Bits", "name", None),
        ("u8", "name", None),
    ] {
        with_subject(KINDS, &format!("Subject = {ty}"), |cx, ty, _| {
            let found = cx.field_type(ty, name).map(|found| {
                assert_eq!(cx.tcx.erase_and_anonymize_regions(found), found);
                with_forced_trimmed_paths!(found.to_string())
            });
            assert_eq!(found.as_deref(), expected, "`{name}` of `{ty}`");
        });
    }
}

// Property: a type dereferences to the target of the impl that is written for it, whatever its
//   lifetimes are. An impl over a type or a constant gives none, and an associated type stays as
//   written.
#[test]
fn only_an_impl_for_the_type_gives_a_target() {
    for (ty, expected) in [
        ("Unit", Some("Lent<'_>")),
        ("Lent<'static>", Some("Unit")),
        ("Empty", Some("<u8 as HasItem>::Item")),
        ("App<Pair>", None),
        ("Row<2>", None),
        ("Box<Pair>", None),
        ("Pair", None),
        ("u8", None),
    ] {
        with_subject(KINDS, &format!("Subject = {ty}"), |cx, ty, _| {
            let found = cx.deref_target(ty).map(|found| {
                assert_eq!(cx.tcx.erase_and_anonymize_regions(found), found);
                with_forced_trimmed_paths!(found.to_string())
            });
            assert_eq!(found.as_deref(), expected, "the target of `{ty}`");
        });
    }
}

// Property: a builder's fields are those of its struct, and any other type's are its own.
#[test]
fn a_builder_has_the_fields_of_its_struct() {
    let alias = "Subject = (Building, Whole, Side, u8)";
    with_subject(KINDS, alias, |cx, tuple, _| {
        let [builder, whole, side, byte] = tuple.tuple_fields()[..] else {
            panic!("the alias has four types");
        };
        let builder = cx.resolve_projection(builder).expect("a derived builder");
        assert_ne!(builder, whole);
        assert_eq!(cx.field_owner(builder), whole);
        for ty in [whole, side, byte] {
            assert_eq!(cx.field_owner(ty), ty);
        }
    });
}

// Property: a position of a tuple struct has its `Index`, only in the form that a program writes
//   and only up to the last field. Another struct, an enum, and a primitive have none.
#[test]
fn only_a_position_of_a_tuple_struct_has_an_index() {
    for (ty, name, expected) in [
        ("Pair", "0", Some("Index<0>")),
        ("Pair", "1", Some("Index<1>")),
        ("Pair", "2", None),
        ("Pair", "01", None),
        ("Pair", "+1", None),
        ("Pair", "x", None),
        ("App<u8>", "0", None),
        ("Unit", "0", None),
        ("Bits", "0", None),
        ("Side", "0", None),
        ("u8", "0", None),
    ] {
        with_subject(KINDS, &format!("Subject = {ty}"), |cx, ty, _| {
            let found = cx.tuple_index_tag(ty, name);
            assert_eq!(found.as_deref(), expected, "`{name}` of `{ty}`");
        });
    }
}

// Property: the required type is that of the impl which matches the obligation above, one for the
//   type itself before one for every type. An impl that gives the field another tag has none.
// Concern: a call can leave a type open, which the tool carries as a placeholder, and the impl
//   can pass it on to the field.
// Handled: such a type gives no answer.
#[test]
fn the_impl_that_matches_gives_the_required_type() {
    let items = "use cgp::core::field::traits::HasField;\n\
                 pub struct App;\n\
                 pub struct Other;\n\
                 pub trait Reads<C, T> {}\n\
                 pub trait Plain {}\n\
                 impl Plain for App {}\n\
                 impl<P: Plain, C: HasField<Symbol!(\"age\"), Value = T>, T> Reads<C, T> for P {}\n\
                 impl<C: HasField<Symbol!(\"age\"), Value = u32>, T> Reads<C, T> for Other {}";
    let alias = "Subject = (App, Other, Symbol!(\"age\"), Symbol!(\"name\"), u8)";
    with_subject(items, alias, |cx, tuple, _| {
        let [app, other, age, name, byte] = tuple.tuple_fields()[..] else {
            panic!("the alias has five types");
        };
        let required = |provider, asked, tag| {
            let parent = obligation(cx, "Reads", &[provider, app, asked]);
            cx.required_field_type(parent, obligation(cx, "HasField", &[app, tag]))
        };
        assert_eq!(required(app, byte, age), Some(byte));
        assert_eq!(required(other, byte, age), Some(cx.tcx.types.u32));
        assert_eq!(required(app, byte, name), None);
        let open = ty::BoundVar::from_u32(0);
        let open = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, open);
        let open = ty::Ty::new_placeholder(cx.tcx, open);
        assert_eq!(required(app, open, age), None);
        assert_eq!(required(other, open, age), Some(cx.tcx.types.u32));
    });
}
