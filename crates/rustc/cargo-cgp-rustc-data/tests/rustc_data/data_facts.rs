//! What the compiler's context answers about a requirement on extensible data, about the names and
//! states in it, and about the calls that a program could make instead.

use cargo_cgp_data::{
    CanFindOptionalConversion as _, CanFindPartialCounterpart as _, CanFindSimilarVariant as _,
    CanNameMember as _, CanNameOnlyMethod as _, CanReadDataBound as _, CanReadRequiredState as _,
    DataBound, DataOperation,
};
use cargo_cgp_facts::{CanCheckDerive as _, CanResolveProjection as _};
use cargo_cgp_partial::Marker;
use cargo_cgp_rustc_handle::RustcFactTypes;
use rustc_middle::ty;

use crate::rustc_data::support::{mismatch, obligation, trait_named, with_subject};

/// `Lent` is a struct with a lifetime, `Building` a builder of `App`, and `Held` the marker that
/// its field is set, which an associated type stands for.
const SHOP: &str = "use cgp::core::field::impls::{\n\
                    CanDowncast, CanDowncastFields, IsNothing, IsOptional, IsPresent, IsVoid,\n\
                    };\n\
                    use cgp::core::field::traits::{BuildField, HasBuilder, UpdateField};\n\
                    use cgp::core::field::types::Index;\n\
                    pub struct Lent<'a> { pub text: &'a str }\n\
                    #[derive(CgpData)]\n\
                    pub struct App { pub name: String }\n\
                    pub type Building = <App as HasBuilder>::Builder;\n\
                    pub type Named = <Building as BuildField<Symbol!(\"name\")>>::Output;\n\
                    pub type Held = <Named as UpdateField<Symbol!(\"name\"), IsNothing>>::Mapper;";

/// An operation over the compiler's types.
type Operation<'tcx> = DataOperation<RustcFactTypes<'tcx>>;

// Property: a bound on a data trait gives its trait, its type without its lifetimes, and its
//   operation, with the tag of one that has a field or a variant. Another trait gives none.
#[test]
fn a_bound_on_a_data_trait_gives_its_operation() {
    let alias = "Subject = (Lent<'static>, Symbol!(\"text\"), IsPresent)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let [owner, tag, state] = tuple.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let one = &[owner][..];
        let two = &[owner, tag][..];
        let update = Operation::UpdateField(tag);
        for (name, types, operation) in [
            ("UpdateField", &[owner, tag, state][..], update),
            ("FinalizeBuild", one, Operation::FinalizeBuild),
            ("ExtractField", two, Operation::ExtractField(tag)),
            ("FinalizeExtract", one, Operation::FinalizeExtract),
            ("FromVariant", two, Operation::FromVariant(tag)),
            ("HasFields", one, Operation::Other),
            ("HasField", two, Operation::Other),
            ("CanDowncast", two, Operation::Other),
        ] {
            let expected = DataBound::<RustcFactTypes<'_>> {
                trait_did: trait_named(cx.tcx, name),
                owner: cx.tcx.erase_and_anonymize_regions(owner),
                operation,
            };
            let found = cx.data_bound(obligation(cx, name, types));
            assert_eq!(found, Some(expected), "`{name}`");
        }
        assert_eq!(cx.data_bound(obligation(cx, "Clone", one)), None);
    });
}

// Property: a trait of the program that has the name of a data trait is none.
#[test]
fn a_programs_own_trait_of_the_name_is_not_read() {
    let items = "pub trait ExtractField<Tag> {}\npub trait CanDowncast<Target> {}";
    with_subject(items, "Subject = (u8, u16)", |cx, tuple, _| {
        for name in ["ExtractField", "CanDowncast"] {
            let own = cx
                .tcx
                .all_traits_including_private()
                .find(|&found| found.is_local() && cx.tcx.item_name(found).as_str() == name)
                .expect("the program declares the trait");
            let bound = ty::TraitRef::new(cx.tcx, own, tuple.tuple_fields());
            assert_eq!(cx.data_bound(bound), None, "`{name}`");
            assert_eq!(cx.partial_counterpart(bound), None, "`{name}`");
        }
    });
}

// Property: a tag names the string of its symbol or the position of its index. Another type names
//   nothing, and neither does an index whose position is a parameter.
#[test]
fn a_tag_names_its_string_or_its_position() {
    for (tag, expected) in [
        ("Symbol!(\"name\")", Some("name")),
        ("Symbol!(\"\")", Some("")),
        ("Index<0>", Some("0")),
        ("Index<12>", Some("12")),
        ("u8", None),
        ("App", None),
    ] {
        with_subject(SHOP, &format!("Subject = {tag}"), |cx, ty, _| {
            assert_eq!(cx.member_name(ty).as_deref(), expected, "`{tag}`");
        });
    }
    with_subject(SHOP, "Subject<const N: usize> = Index<N>", |cx, ty, _| {
        assert_eq!(cx.member_name(ty), None, "an open position");
    });
}

// Property: the required state is that of the marker which the update's `Mapper` has to be. A type
//   that is no marker is another state, and so is an associated type that stands for one. A
//   mismatch on another associated type requires none.
#[test]
fn only_the_mapper_of_an_update_requires_a_state() {
    for (expected, state) in [
        ("IsPresent", Marker::Present),
        ("IsNothing", Marker::Nothing),
        ("IsVoid", Marker::Void),
        ("IsOptional", Marker::Optional),
        ("App", Marker::Other),
        ("Held", Marker::Other),
    ] {
        let alias = format!("Subject = (Building, Symbol!(\"name\"), IsPresent, {expected})");
        with_subject(SHOP, &alias, |cx, tuple, _| {
            let types = tuple.tuple_fields();
            let update = obligation(cx, "UpdateField", &types[..3]);
            let on = |assoc| cx.required_state(&mismatch(cx, update, assoc, types[3]));
            assert_eq!(on("Mapper"), Some(state), "`{expected}`");
            assert_eq!(on("Value"), None, "`{expected}`");
            assert_eq!(on("Output"), None, "`{expected}`");
        });
    }
    // The associated type of the last case does stand for a marker.
    with_subject(SHOP, "Subject = (Held, IsPresent)", |cx, tuple, _| {
        let [held, present] = tuple.tuple_fields()[..] else {
            panic!("the alias has two types");
        };
        assert_ne!(held, present);
        assert_eq!(cx.resolve_projection(held), Some(present));
    });
}

// Property: a similar variant is the closest that an enum declares, and the first of two that are
//   as close. A variant of the name itself is none, and neither is a field.
#[test]
fn only_a_variant_of_an_enum_is_similar() {
    let items = "pub enum Shape { Circles, Circle, Circla, Square, Usernam, Username }\n\
                 pub struct App { pub name: u8 }\n\
                 pub union Bits { pub name: u8 }";
    for (owner, name, expected) in [
        ("Shape", "CIRCLE", Some("Circle")),
        ("Shape", "Circlee", Some("Circles")),
        ("Shape", "UserName", Some("Username")),
        ("Shape", "Square", None),
        ("Shape", "Triangle", None),
        ("App", "nama", None),
        ("Bits", "nama", None),
        ("u8", "nama", None),
    ] {
        with_subject(items, &format!("Subject = {owner}"), |cx, ty, _| {
            let found = cx.similar_variant(ty, name);
            assert_eq!(found.as_deref(), expected, "`{name}` on `{owner}`");
        });
    }
}

// Property: a trait with exactly one method is called by it, whatever else it declares.
#[test]
fn only_a_trait_with_one_method_is_called_by_it() {
    let items = "pub trait Empty { type Item; const SIZE: u8; }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        for (name, expected) in [
            ("FinalizeBuild", Some("finalize_build")),
            ("CanDowncast", Some("downcast")),
            ("ToOptional", Some("to_optional")),
            ("HasExtractor", None),
            ("Empty", None),
        ] {
            let found = cx.only_method(trait_named(cx.tcx, name));
            assert_eq!(found.as_deref(), expected, "`{name}`");
        }
    });
}

// Property: the conversion of a type is the bound of `ToOptional` on it, whether it holds or not.
#[test]
fn a_conversion_is_asked_of_the_type_itself() {
    with_subject(SHOP, "Subject = (Building, App)", |cx, tuple, _| {
        for ty in tuple.tuple_fields() {
            let ty = cx.resolve_projection(ty).expect("a type");
            let call = cx.optional_conversion(ty).expect("CGP has the trait");
            let bound = obligation(cx, "ToOptional", &[ty]);
            assert_eq!(call.trait_did, bound.def_id);
            assert_eq!(call.obligation.skip_binder().trait_ref, bound);
        }
    });
}

// Property: a downcast has the one of an extractor for its counterpart, over the same types and
//   whether it holds or not. No other operation has one, the counterpart itself included.
#[test]
fn only_a_downcast_has_a_counterpart() {
    with_subject(SHOP, "Subject = (App, u8)", |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let call = cx
            .partial_counterpart(obligation(cx, "CanDowncast", types))
            .expect("a downcast has a counterpart");
        let expected = obligation(cx, "CanDowncastFields", types);
        assert_eq!(call.trait_did, expected.def_id);
        assert_eq!(call.obligation.skip_binder().trait_ref, expected);
        for name in ["CanDowncastFields", "CanUpcast", "CanBuildFrom"] {
            let other = obligation(cx, name, types);
            assert_eq!(cx.partial_counterpart(other), None, "`{name}`");
        }
    });
}

// Property: a derive applies to the kinds that it accepts, each of the crate's own. A union is no
//   kind that one accepts.
#[test]
fn a_derive_applies_to_its_kinds() {
    let items = "pub struct Plain { pub name: String }\n\
                 pub enum Side { Left(u8) }\n\
                 pub union Bits { pub byte: u8 }";
    for (ty, fields, builds, extracts) in [
        ("Plain", true, true, false),
        ("Side", true, false, true),
        ("Bits", false, false, false),
        ("Vec<u8>", false, false, false),
        ("Option<u8>", false, false, false),
        ("&'static Plain", false, false, false),
    ] {
        with_subject(items, &format!("Subject = {ty}"), |cx, subject, _| {
            for (derive, expected) in [
                ("HasFields", fields),
                ("BuildField", builds),
                ("ExtractField", extracts),
                ("FromVariant", extracts),
            ] {
                assert_eq!(
                    cx.derive_applies(subject, derive),
                    expected,
                    "`{derive}` on `{ty}`"
                );
            }
        });
    }
}
