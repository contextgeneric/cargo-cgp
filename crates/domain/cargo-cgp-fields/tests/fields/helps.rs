//! The `help`s of the causes in a struct's field.

use cargo_cgp_borrow_shape::BorrowShape;
use cargo_cgp_cause::CanMergeCauses as _;
use cargo_cgp_fields::{
    CopiedFieldFix, CopiedFieldNotCopy, Field, FieldFix, FieldIssue, FieldTyText, ReadSource,
};

use super::support::{
    DomainCx, Leaf, app_cause, consumer, dependency_tree_leaf, fix_help_messages,
    helps_of_two_routes,
};

/// A missing field `name` on `owner`, confirmed to be fixed by adding it, whose requirement states
/// `ty` as its type.
fn typed_missing_field(name: &str, owner: &str, ty: Option<&str>) -> Leaf {
    let ty = ty.map(|ty| FieldTyText::Writable(ty.to_owned()));
    missing_field(name, owner, ty)
}

/// A missing field `name` on `owner`, confirmed to be fixed by adding it, with the text `ty`.
fn missing_field(name: &str, owner: &str, ty: Option<FieldTyText>) -> Leaf {
    Leaf::Field(Field {
        name: name.to_owned(),
        owner: owner.to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            confirmed: true,
            ty,
            similar: None,
            index_tag: None,
        },
    })
}

// Property: a confirmed missing field's `help` names the type its requirement states
//   (`FieldFix::ty`'s doc).
#[test]
fn a_missing_field_help_names_the_type_its_requirement_states() {
    let causes = [app_cause(typed_missing_field("height", "App", Some("f64")))];
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add the field `height: f64` to `App`".to_owned()]
    );
}

// Property: missing fields on one struct share one `help`, naming them in written order
//   (`merge_helps`'s doc).
#[test]
fn missing_fields_on_one_struct_share_one_help_in_written_order() {
    let causes = [
        app_cause(typed_missing_field("alpha", "App", Some("u64"))),
        app_cause(typed_missing_field("beta", "App", None)),
        app_cause(typed_missing_field("gamma", "App", Some("String"))),
        app_cause(typed_missing_field("delta", "Other", Some("u8"))),
    ];
    assert_eq!(
        fix_help_messages(&causes),
        vec![
            "add the fields `alpha: u64`, `beta`, and `gamma: String` to `App`".to_owned(),
            "add the field `delta: u8` to `Other`".to_owned(),
        ]
    );
}

// Property: a field is named with its type only when every route to it agrees on the type (the
//   error-code catalog's `CGP-E110`;
//   cgp-knowledge-base/cargo-cgp/implementation/causes/fields.md).
#[test]
fn a_field_reached_with_two_required_types_is_one_cause_named_without_a_type() {
    // The required type is not part of the cause's identity, so the two routes stay one cause; they
    // disagree on the type, so the help names the field alone.
    let causes = DomainCx.from_sub_chains([
        (
            typed_missing_field("height", "App", Some("f64")),
            vec![consumer("CanRun", "App")],
        ),
        (
            typed_missing_field("height", "App", Some("u32")),
            vec![consumer("CanWalk", "App")],
        ),
    ]);
    assert_eq!(causes.len(), 1);
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add the field `height` to `App`".to_owned()]
    );

    // Routes that agree keep the type.
    let causes = DomainCx.from_sub_chains([
        (
            typed_missing_field("height", "App", Some("f64")),
            vec![consumer("CanRun", "App")],
        ),
        (
            typed_missing_field("height", "App", Some("f64")),
            vec![consumer("CanWalk", "App")],
        ),
    ]);
    assert_eq!(
        fix_help_messages(&causes),
        vec!["add the field `height: f64` to `App`".to_owned()]
    );
}

// Property: the `help` to add fields is there only when a struct can declare each of them as the
//   `help` writes it. One type without its lifetime takes it away for the whole struct, and leaves
//   another struct's alone.
#[test]
fn a_type_without_its_lifetime_takes_the_help_of_its_struct_away() {
    let note = || {
        let ty = FieldTyText::OmitsLifetime("&str".to_owned());
        app_cause(missing_field("note", "App", Some(ty)))
    };
    let name = || app_cause(typed_missing_field("name", "App", Some("String")));
    let other = || app_cause(typed_missing_field("delta", "Other", Some("u8")));
    assert!(fix_help_messages(&[note()]).is_empty());
    for causes in [
        [note(), name(), other()],
        [name(), other(), note()],
        [other(), note(), name()],
    ] {
        assert_eq!(
            fix_help_messages(&causes),
            ["add the field `delta: u8` to `Other`"]
        );
    }
}

// Property: a near miss is named also beside a type without its lifetime.
#[test]
fn a_near_miss_stays_beside_a_type_without_its_lifetime() {
    let field = Leaf::Field(Field {
        name: "txet".to_owned(),
        owner: "View<'_>".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            confirmed: true,
            ty: Some(FieldTyText::OmitsLifetime("&str".to_owned())),
            similar: Some("text".to_owned()),
            index_tag: None,
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(field)]),
        ["a similar field exists on `View<'_>`: `text`"]
    );
}

// Property: two routes that disagree on the type name the field alone, also when one of the types
//   lacks its lifetime, and two that agree on such a type have no `help`.
#[test]
fn routes_that_disagree_on_a_borrowed_type_name_the_field_alone() {
    let omitted = |text: &str| Some(FieldTyText::OmitsLifetime(text.to_owned()));
    let help_of = |mine, theirs| {
        let causes = DomainCx.from_sub_chains([
            (
                missing_field("note", "App", mine),
                vec![consumer("CanRun", "App")],
            ),
            (
                missing_field("note", "App", theirs),
                vec![consumer("CanWalk", "App")],
            ),
        ]);
        fix_help_messages(&causes)
    };
    let alone = ["add the field `note` to `App`"];
    let string = || Some(FieldTyText::Writable("String".to_owned()));
    assert_eq!(help_of(omitted("&str"), string()), alone);
    assert_eq!(help_of(string(), omitted("&str")), alone);
    assert_eq!(help_of(omitted("&str"), omitted("&u8")), alone);
    assert!(help_of(omitted("&str"), omitted("&str")).is_empty());
}

// Property: a missing field whose fix is not confirmed on every route gets no add-field `help`
//   (`FieldFix::confirmed`'s doc).
#[test]
fn a_missing_field_whose_fix_is_unconfirmed_gets_no_help() {
    // Its struct implements `HasField` for no field, so the derive may be missing as well.
    let leaf = Leaf::Field(Field {
        name: "name".to_owned(),
        owner: "App".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix::default(),
    });
    assert!(fix_help_messages(&[app_cause(leaf.clone())]).is_empty());

    // One route that cannot confirm the fix makes the merged cause unconfirmed.
    let causes = DomainCx.from_sub_chains([
        (
            typed_missing_field("name", "App", Some("String")),
            vec![consumer("CanRun", "App")],
        ),
        (leaf, vec![consumer("CanWalk", "App")]),
    ]);
    assert!(fix_help_messages(&causes).is_empty());
}

// Property: a near miss is named even when its cause's own fix is not confirmed
//   (`CanHelpCause::cause_helps`'s doc).
#[test]
fn a_near_miss_needs_no_confirmed_fix() {
    // A struct that does not derive `HasField` gets no add-field help, but its similar field is
    // still named.
    let field = Leaf::Field(Field {
        name: "widht".to_owned(),
        owner: "Shape".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            similar: Some("width".to_owned()),
            ..FieldFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(field)]),
        vec!["a similar field exists on `Shape`: `width`".to_owned()]
    );
}

// Property: no `help` asks for a change of a struct of another crate, and a similar field of it is
//   named.
#[test]
fn a_struct_of_another_crate_is_not_to_be_changed() {
    let helps = |similar: Option<&str>| {
        let field = Leaf::Field(Field {
            name: "titel".to_owned(),
            owner: "Person".to_owned(),
            issue: FieldIssue::Foreign {
                holder: "Person".to_owned(),
            },
            fix: FieldFix {
                similar: similar.map(str::to_owned),
                ..FieldFix::default()
            },
        });
        fix_help_messages(&[app_cause(field)])
    };
    assert!(helps(None).is_empty());
    let named = "a similar field exists on `Person`: `title`";
    assert_eq!(helps(Some("title")), [named]);
}

// Property: a tuple-struct field written as a string tag gets the `Index` tag `help` alone, since a
//   tuple struct cannot gain a named field (the error-code catalog's `CGP-E110`).
#[test]
fn a_tuple_field_tagged_by_a_string_names_its_index_tag() {
    // A tuple struct cannot gain a named field, so only the `Index` tag is named.
    let field = Leaf::Field(Field {
        name: "0".to_owned(),
        owner: "Pair".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            index_tag: Some("Index<0>".to_owned()),
            ..FieldFix::default()
        },
    });
    assert_eq!(
        fix_help_messages(&[app_cause(field)]),
        vec![
            "a field of the tuple struct `Pair` is keyed by `Index<0>`, not by `Symbol!(\"0\")`"
                .to_owned()
        ]
    );
}

/// A field `field` of `App`, of type `field_ty`, that a function on `App` reads by value through
/// `CopyField`.
fn copied_field(field: &str, field_ty: &str, borrow: BorrowShape, clone: bool) -> Leaf {
    let source = Some(ReadSource::Context);
    Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
        field: field.to_owned(),
        owner: "App".to_owned(),
        field_ty: field_ty.to_owned(),
        fix: CopiedFieldFix {
            borrow,
            clone,
            source,
            read_as: None,
        },
    })
}

// Property: a field read by value whose type is not `Copy` gets the `CGP-E131` lead and one
//   `help`. The `help` borrows the field, and it offers `CloneField` with its `use` only for a type
//   that is `Clone` (the error-code catalog's `CGP-E131`).
#[test]
fn a_copied_field_names_the_borrow_and_the_clone_when_it_is_clone() {
    let clonable = copied_field("name", "String", BorrowShape::Str, true);
    assert_eq!(
        dependency_tree_leaf(&clonable),
        "[CGP-E131] the field `name` of `App` is read by value, and `String` is not `Copy`"
    );
    assert_eq!(
        fix_help_messages(&[app_cause(clonable)]),
        vec![
            "borrow the field, as `name: &str`, or clone it, as `#[implicit(CloneField)] name: \
             String` with `use cgp::core::field::impls::CloneField;`"
                .to_owned()
        ]
    );
    let unclonable = copied_field("handle", "Handle", BorrowShape::Ref, false);
    assert_eq!(
        fix_help_messages(&[app_cause(unclonable)]),
        vec!["borrow the field, as `handle: &Handle`".to_owned()]
    );
}

// Property: one copied field reached by two routes keeps `CloneField` in its `help` only when
//   both routes confirm `Clone`. The reconciled fix must hold for every route.
#[test]
fn a_copied_field_keeps_the_clone_only_when_every_route_confirms_it() {
    let helps = helps_of_two_routes([
        copied_field("name", "String", BorrowShape::Str, true),
        copied_field("name", "String", BorrowShape::Str, false),
    ]);
    assert_eq!(helps, vec!["borrow the field, as `name: &str`".to_owned()]);
}

/// The field `name` of `App`, a `String` that can be cloned, read by value from `source`.
fn name_read_from(source: Option<ReadSource>) -> Leaf {
    Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
        field: "name".to_owned(),
        owner: "App".to_owned(),
        field_ty: "String".to_owned(),
        fix: CopiedFieldFix {
            borrow: BorrowShape::Str,
            clone: true,
            source,
            read_as: None,
        },
    })
}

/// The `help` of `name_read_from(ReadSource::Argument)`.
const KEEPS_THE_IN: &str = "borrow the field, as `name: &str`, or clone it and keep the `in`, as \
                            `#[implicit(CloneField in ...)] name: String` with \
                            `use cgp::core::field::impls::CloneField;`";

/// The `help` of a read whose source is not known.
const WRITES_NO_ATTRIBUTE: &str = "borrow the field, as `name: &str`, or clone it through \
                                   `CloneField` in its `#[implicit]` attribute, with \
                                   `use cgp::core::field::impls::CloneField;`";

// Property: the `help` on a field of another argument keeps the attribute's `in`, and one without a
//   known source writes no attribute (the error-code catalog's `CGP-E131`).
#[test]
fn a_copied_field_of_an_argument_keeps_its_source() {
    let helps = |source| fix_help_messages(&[app_cause(name_read_from(source))]);
    assert_eq!(helps(Some(ReadSource::Argument)), [KEEPS_THE_IN]);
    assert_eq!(helps(None), [WRITES_NO_ATTRIBUTE]);
}

// Concern: one function reads the field from its context, and another takes the same type as an
//   argument. The two are one cause, and either attribute would be wrong for the other function.
// Handled: the merge keeps the source only where both routes agree on it.
#[test]
fn routes_with_different_sources_write_no_attribute() {
    let [context, argument] =
        [ReadSource::Context, ReadSource::Argument].map(|source| name_read_from(Some(source)));
    let helps = helps_of_two_routes([context, argument.clone()]);
    assert_eq!(helps, [WRITES_NO_ATTRIBUTE]);
    assert_eq!(
        helps_of_two_routes([argument.clone(), argument]),
        [KEEPS_THE_IN]
    );
}
