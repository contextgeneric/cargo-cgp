//! The cause of a field that is absent, underived, or of another type, over structs that the
//! compiler built.

use cargo_cgp_fields::{Field, FieldFix, FieldIssue, FieldTyText, FieldTypeMismatch};
use cargo_cgp_leaf::Leaf;
use rustc_middle::ty::{self, Ty};

use crate::rustc_context::causes::{Unmet, cause_of, classify_leaf, obligation};
use crate::rustc_context::subject::with_subject;

/// `App` derives `HasField` and `Plain` does not. `Outer` reaches `Plain` through `Middle`, and
/// `Left` and `Right` each reach the other. `Bag` reaches `Plain` for one type alone, `Open`
/// through an impl over its parameter, and `Guard` through one over its lifetime. `Shelf` holds a
/// generic field, and `Lent` one with a lifetime. `Pair` is a tuple struct, and `Side` an enum with
/// a variant of a named field.
const SHOP: &str = "use core::ops::Deref;\n\
                    use cgp::core::field::traits::HasField;\n\
                    #[derive(HasField)]\n\
                    pub struct App { pub first_name: String }\n\
                    pub struct Plain { pub title: String }\n\
                    pub struct Middle(pub Plain);\n\
                    pub struct Outer(pub Middle);\n\
                    impl Deref for Middle { type Target = Plain; fn deref(&self) -> &Plain { &self.0 } }\n\
                    impl Deref for Outer { type Target = Middle; fn deref(&self) -> &Middle { &self.0 } }\n\
                    pub struct Left(pub Box<Right>);\n\
                    pub struct Right(pub Box<Left>);\n\
                    impl Deref for Left { type Target = Right; fn deref(&self) -> &Right { &self.0 } }\n\
                    impl Deref for Right { type Target = Left; fn deref(&self) -> &Left { &self.0 } }\n\
                    pub struct Bag<T>(pub Plain, pub T);\n\
                    impl Deref for Bag<u8> { type Target = Plain; fn deref(&self) -> &Plain { &self.0 } }\n\
                    pub struct Open<T>(pub Plain, pub T);\n\
                    impl<T> Deref for Open<T> { type Target = Plain; fn deref(&self) -> &Plain { &self.0 } }\n\
                    pub struct Guard<'a>(pub &'a Plain);\n\
                    impl<'a> Deref for Guard<'a> { type Target = Plain; fn deref(&self) -> &Plain { self.0 } }\n\
                    pub struct Shelf<T> { pub item: T }\n\
                    pub struct Lent<'a> { pub text: &'a str }\n\
                    #[derive(HasField)]\n\
                    pub struct Pair(pub u8, pub u16);\n\
                    pub enum Side { Only { title: String } }\n\
                    #[cgp_type]\n\
                    pub trait HasUnitType { type Unit; }\n\
                    delegate_components! { App { UnitTypeProviderComponent: UseType<u64> } }\n\
                    pub trait HasAge {}\n\
                    impl<C: HasField<Symbol!(\"title\"), Value = u16> + HasField<Symbol!(\"age\"), Value = u32>> HasAge for C {}\n\
                    pub trait HasAny<T> {}\n\
                    impl<C: HasField<Symbol!(\"age\"), Value = T>, T> HasAny<T> for C {}\n\
                    pub trait HasOpen {}\n\
                    impl<C: HasField<Symbol!(\"age\"), Value = T>, T> HasOpen for C {}\n\
                    pub trait HasLoose {}\n\
                    impl<C: HasField<Symbol!(\"age\")>> HasLoose for C {}\n\
                    pub trait HasOne {}\n\
                    impl HasOne for Pair {}";

/// The obligation that `owner` has the field `name`.
fn field_of(owner: &str, name: &str) -> String {
    format!("{owner}, Symbol!(\"{name}\")")
}

/// The cause of the missing or underived field `name` of `owner`.
fn field(owner: &str, name: &str, issue: FieldIssue, fix: FieldFix) -> Option<Leaf> {
    Some(Leaf::Field(Field {
        name: name.to_owned(),
        owner: owner.to_owned(),
        issue,
        fix,
    }))
}

/// Check what the classifier finds of the field `title` on `owner`.
fn check_title(owner: &str, issue: FieldIssue) {
    let types = field_of(owner, "title");
    let found = cause_of(SHOP, Unmet::bound("HasField", &types));
    // A lifetime of the owner is erased.
    let owner = owner.replace("'static", "'_");
    assert_eq!(found, field(&owner, "title", issue, FieldFix::default()));
}

// Property: a field that the struct declares is there without its derive, and so is one that a
//   chain of `Deref` targets leads to, which names the target that declares it.
#[test]
fn a_declared_field_lacks_its_derive() {
    check_title("Plain", FieldIssue::Present);
    for owner in ["Middle", "Outer", "Bag<u8>", "Guard<'static>"] {
        let target = "Plain".to_owned();
        check_title(owner, FieldIssue::PresentViaDeref { target });
    }
}

// Concern: two types that each lead to the other through `Deref` have a chain without an end.
// Handled: the search stops after a fixed number of targets, and the field is missing.
#[test]
fn a_cycle_of_deref_targets_ends() {
    check_title("Left", FieldIssue::Missing);
}

// Property: a `Deref` impl for another instance leads nowhere, and neither does an impl over a
//   parameter, whose `Self` is not the type itself.
#[test]
fn only_an_impl_for_the_type_itself_is_followed() {
    check_title("Bag<u16>", FieldIssue::Missing);
    check_title("Open<u8>", FieldIssue::Missing);
}

// Property: a primitive type has no field, and no fix.
#[test]
fn a_primitive_has_no_field() {
    check_title("u8", FieldIssue::Missing);
}

/// The fix of the missing field `age` of `App`, which the obligation `parent` requires.
fn check_age(parent: Option<(&str, &str)>, ty: Option<&str>) {
    let ty = ty.map(|ty| FieldTyText::Writable(ty.to_owned()));
    check_age_text(parent, ty);
}

/// The same, for the text of the type.
fn check_age_text(parent: Option<(&str, &str)>, ty: Option<FieldTyText>) {
    let types = field_of("App", "age");
    let unmet = Unmet {
        parent,
        ..Unmet::bound("HasField", &types)
    };
    let fix = FieldFix {
        confirmed: true,
        ty,
        ..FieldFix::default()
    };
    let expected = field("App", "age", FieldIssue::Missing, fix);
    assert_eq!(cause_of(SHOP, unmet), expected, "below {parent:?}");
}

// Property: the fix names the type that the obligation above gives this field, and not that of
//   another field.
#[test]
fn a_missing_field_gets_the_type_that_is_required() {
    check_age(Some(("HasAge", "App")), Some("u32"));
    check_age(Some(("HasAny", "App, Vec<u8>")), Some("Vec<u8>"));
}

// Property: a required type that borrows is told from one that does not, by the lifetime that its
//   text leaves out.
#[test]
fn a_required_type_that_borrows_omits_its_lifetime() {
    let omitted = |text: &str| Some(FieldTyText::OmitsLifetime(text.to_owned()));
    check_age_text(Some(("HasAny", "App, &'static str")), omitted("&str"));
    check_age(Some(("HasAny", "App, String")), Some("String"));
    check_age(Some(("HasAny", "App, fn(&u8)")), Some("fn(&u8)"));
}

// Property: the fix names no type without an obligation above, where no impl matches it, where its
//   impl gives the field none or leaves it open, and where the type is a parameter or an associated
//   type.
#[test]
fn a_missing_field_gets_no_type_that_the_program_could_not_write() {
    check_age(None, None);
    check_age(Some(("HasOne", "App")), None);
    check_age(Some(("HasLoose", "App")), None);
    check_age(Some(("HasOpen", "App")), None);
    check_age(Some(("HasAny", "App, Unknown")), None);
    check_age(Some(("HasAny", "App, <Pair as HasUnitType>::Unit")), None);
}

// Concern: the walk takes the obligation above out of its binder, so it can hold a bound lifetime,
//   which the compiler refuses to match with an impl.
// Handled: such an obligation gives no type.
#[test]
fn an_obligation_with_a_bound_lifetime_gives_no_type() {
    let alias = "Subject = (App, Symbol!(\"age\"), u8)";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let [app, tag, byte] = tuple.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let bound = ty::BoundRegion {
            var: ty::BoundVar::from_u32(0),
            kind: ty::BoundRegionKind::Anon,
        };
        let bound = ty::Region::new_bound(cx.tcx, ty::INNERMOST, bound);
        let reference = Ty::new_imm_ref(cx.tcx, bound, byte);
        let parent = obligation(cx, "HasAny", &[app, reference]);
        let leaf_ref = obligation(cx, "HasField", &[app, tag]);
        let Some(Leaf::Field(found)) = classify_leaf(cx, leaf_ref, app, Some(parent), None) else {
            panic!("the cause is a field");
        };
        assert_eq!(found.fix.ty, None);
        assert!(found.fix.confirmed);
    });
}

// Property: a similar field is one that the struct declares by name.
#[test]
fn a_similar_field_is_named() {
    let types = field_of("App", "frist_name");
    let fix = FieldFix {
        confirmed: true,
        similar: Some("first_name".to_owned()),
        ..FieldFix::default()
    };
    assert_eq!(
        cause_of(SHOP, Unmet::bound("HasField", &types)),
        field("App", "frist_name", FieldIssue::Missing, fix)
    );
}

// Property: a position of a tuple struct gets its `Index`, and adding a field to the struct is not
//   offered. Its fields have no names, so none of them is similar.
#[test]
fn a_position_of_a_tuple_struct_gets_its_index() {
    for (name, index_tag) in [
        ("1", Some("Index<1>")),
        ("2", None),
        ("01", None),
        ("x", None),
    ] {
        let types = field_of("Pair", name);
        let fix = FieldFix {
            index_tag: index_tag.map(str::to_owned),
            ..FieldFix::default()
        };
        assert_eq!(
            cause_of(SHOP, Unmet::bound("HasField", &types)),
            field("Pair", name, FieldIssue::Missing, fix)
        );
    }
}

// Property: a field that an `Index` keys is named by its position where it has another type, and is
//   an ordinary bound where the struct lacks it.
#[test]
fn a_field_by_position_is_named_where_it_is_there() {
    let absent = Unmet::bound("HasField", "Pair, cgp::core::field::types::Index<2>");
    let found = cause_of(SHOP, absent);
    assert!(matches!(found, Some(Leaf::Bound(_))), "{found:?}");
    let other_type = Unmet::bound("HasField", "Pair, cgp::core::field::types::Index<1>");
    let cause = FieldTypeMismatch {
        name: "1".to_owned(),
        owner: "Pair".to_owned(),
        expected: "String".to_owned(),
        expected_normalized: None,
        actual: "u16".to_owned(),
    };
    let found = cause_of(SHOP, other_type.giving("Value", "String"));
    assert_eq!(found, Some(Leaf::FieldTypeMismatch(cause)));
}

/// Check the mismatch of the field `name` of `owner`, which has to be `expected`.
fn check_mismatch(owner: &str, name: &str, expected: &str, reduced: Option<&str>, actual: &str) {
    let types = field_of(owner, name);
    let unmet = Unmet::bound("HasField", &types).giving("Value", expected);
    // A lifetime of the owner is erased.
    let owner = owner.replace("'static", "'_");
    let cause = FieldTypeMismatch {
        name: name.to_owned(),
        owner,
        expected: expected.to_owned(),
        expected_normalized: reduced.map(str::to_owned),
        actual: actual.to_owned(),
    };
    assert_eq!(cause_of(SHOP, unmet), Some(Leaf::FieldTypeMismatch(cause)));
}

// Property: a mismatch names the type that the struct declares, with its arguments in place of its
//   parameters and without its lifetimes, and `_` where the struct declares no such field.
#[test]
fn a_mismatch_names_the_declared_type() {
    check_mismatch("Shelf<u8>", "item", "String", None, "u8");
    check_mismatch("Lent<'static>", "text", "String", None, "&str");
    check_mismatch("App", "age", "String", None, "_");
    check_mismatch("Pair", "1", "String", None, "u16");
    check_mismatch("Side", "title", "u8", None, "_");
    check_mismatch("u8", "title", "u8", None, "_");
}

// Property: a required type that goes through the wiring keeps its form, with what it reduces to
//   beside it, if it reduces.
#[test]
fn a_required_type_through_the_wiring_keeps_its_form() {
    let unit = "<App as HasUnitType>::Unit";
    check_mismatch("App", "first_name", unit, Some("u64"), "String");
    let open = "<Pair as HasUnitType>::Unit";
    check_mismatch("App", "first_name", open, None, "String");
}
