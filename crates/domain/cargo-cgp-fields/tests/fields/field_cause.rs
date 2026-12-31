//! The cause that a requirement on a field is, over a program given as lists.

use cargo_cgp_facts::ProjectionMismatch;
use cargo_cgp_fields::{
    CanFindFieldIssue as _, CanNameFieldCause as _, Field, FieldFix, FieldIssue, FieldLeaf,
    FieldTyText, FieldTypeMismatch,
};

use super::fact_cx::TestTy::{self, Builder, Index, Named, Symbol};
use super::fact_cx::{TestBound, TestFactCx};

/// The type of a field as its owner gives it, which each program below settles or leaves open.
pub const GIVEN: TestTy = Named("<App as HasField>::Value");

/// A program where `App` has the field `first_name`, and derives `HasField`.
fn program() -> TestFactCx {
    TestFactCx {
        settled: vec![(GIVEN, Named("String"))],
        fields: vec![("App", "first_name", Named("String"))],
        derived: vec!["App"],
        ..TestFactCx::default()
    }
}

/// The requirement that `owner` has the field of `tag`.
fn field_of(owner: TestTy, tag: TestTy) -> TestBound {
    TestBound {
        ty: owner,
        trait_name: "HasField",
        arg: tag,
        context: None,
    }
}

/// The obligation `App: HasAge<App>`, whose impl requires the fields.
const PARENT: TestBound = TestBound {
    ty: Named("App"),
    trait_name: "HasAge",
    arg: Named("App"),
    context: None,
};

/// The cause that `cx` names for the field `name` of `owner`, below [`PARENT`].
fn unmet(cx: &TestFactCx, owner: &'static str, name: &'static str) -> Field {
    let bound = field_of(Named(owner), Symbol(name));
    match cx.field_cause(bound, Some(PARENT), None) {
        Some(FieldLeaf::Field(cause)) => cause,
        found => panic!("`{name}` of `{owner}` is a field that is not there: {found:?}"),
    }
}

/// Check the issue of the field `title` on `App`, where each type of `derefs` leads to the next.
fn check_issue(derefs: &[&'static str], declaring: &[&'static str], expected: FieldIssue) {
    let types: Vec<_> = derefs.iter().map(|name| Named(name)).collect();
    let cx = TestFactCx {
        fields: declaring
            .iter()
            .map(|&owner| (owner, "title", Named("String")))
            .collect(),
        derefs: types.windows(2).map(|pair| (pair[0], pair[1])).collect(),
        ..TestFactCx::default()
    };
    let found = cx.field_issue(Named("App"), "title");
    assert_eq!(found, expected, "through {derefs:?} to {declaring:?}");
}

// Property: the postconditions of `field_issue`: the type itself comes first, and then the first
//   type on the way that declares the field.
#[test]
fn the_nearest_declaration_decides_the_issue() {
    let via = |target: &str| FieldIssue::PresentViaDeref {
        target: target.to_owned(),
    };
    check_issue(&["App", "Inner"], &["App", "Inner"], FieldIssue::Present);
    check_issue(&["App", "Inner"], &["Inner"], via("Inner"));
    check_issue(&["App", "Inner", "Core"], &["Inner", "Core"], via("Inner"));
    check_issue(&["App", "Inner", "Core"], &["Core"], via("Core"));
    check_issue(&["App", "Inner"], &["Other"], FieldIssue::Missing);
    check_issue(&["App"], &[], FieldIssue::Missing);
}

// Property: the postcondition of `field_issue` on a struct of another crate: it is named exactly
//   when it is the holder, so one that lies on the way to a struct of the program, or behind it, is
//   not. A type without named fields is no such struct.
#[test]
fn a_struct_of_another_crate_is_named_where_it_is_the_holder() {
    let foreign = |holder: &str| FieldIssue::Foreign {
        holder: holder.to_owned(),
    };
    let via = |target: &str| FieldIssue::PresentViaDeref {
        target: target.to_owned(),
    };
    for (of_other_crate, declaring, expected) in [
        ("App", vec!["App"], foreign("App")),
        ("App", vec![], foreign("App")),
        ("App", vec!["Inner"], via("Inner")),
        ("Inner", vec!["Inner"], foreign("Inner")),
        ("Inner", vec!["App", "Inner"], FieldIssue::Present),
        ("Inner", vec![], FieldIssue::Missing),
        ("Unit", vec![], FieldIssue::Missing),
    ] {
        let mut fields: Vec<_> = declaring
            .iter()
            .map(|&owner| (owner, "title", Named("String")))
            .collect();
        fields.extend(["App", "Inner"].map(|owner| (owner, "other", Named("u8"))));
        let cx = TestFactCx {
            fields,
            foreign: vec![Named(of_other_crate)],
            derefs: vec![(Named("App"), Named("Inner"))],
            ..TestFactCx::default()
        };
        let owner = if of_other_crate == "Unit" {
            "Unit"
        } else {
            "App"
        };
        let found = cx.field_issue(Named(owner), "title");
        assert_eq!(found, expected, "{of_other_crate} with {declaring:?}");
    }
}

// Property: a struct of another crate has a similar field for a `help` when it has an impl of
//   `HasField`, and no other fact, since nothing can be added to it.
#[test]
fn a_struct_of_another_crate_can_only_be_read_otherwise() {
    let mut cx = program();
    cx.fields.push(("Plain", "first_name", Named("String")));
    cx.foreign = vec![Named("App"), Named("Plain")];
    cx.similar = vec![("frist_name", "first_name")];
    cx.required = vec![("HasAge", Symbol("frist_name"), Named("String"))];
    let similar = FieldFix {
        similar: Some("first_name".to_owned()),
        ..FieldFix::default()
    };
    for (owner, fix) in [("App", similar), ("Plain", FieldFix::default())] {
        let cause = unmet(&cx, owner, "frist_name");
        let holder = owner.to_owned();
        assert_eq!(cause.issue, FieldIssue::Foreign { holder });
        assert_eq!(cause.fix, fix, "`{owner}`");
    }
}

// Concern: a chain of `Deref` targets can have no end, and a chain with one can be long.
// Handled: the search follows 16 targets, so the sixteenth still counts and the next one does not.
#[test]
fn the_search_follows_sixteen_targets() {
    let chain: Vec<&'static str> = "App t1 t2 t3 t4 t5 t6 t7 t8 t9 t10 t11 t12 t13 t14 t15 t16 t17"
        .split(' ')
        .collect();
    let sixteenth = FieldIssue::PresentViaDeref {
        target: "t16".to_owned(),
    };
    check_issue(&chain, &["t16"], sixteenth);
    check_issue(&chain, &["t17"], FieldIssue::Missing);
    check_issue(&["App", "Back", "App"], &[], FieldIssue::Missing);
}

// Property: a field that is there without its derive has no fact for a `help`, whatever the program
//   would give for a missing one.
#[test]
fn a_declared_field_has_no_fix() {
    let mut cx = program();
    cx.similar = vec![("first_name", "last_name"), ("title", "first_name")];
    cx.required = vec![("HasAge", Symbol("title"), Named("String"))];
    cx.fields.push(("Inner", "title", Named("String")));
    cx.derefs = vec![(Named("App"), Named("Inner"))];
    let present = unmet(&cx, "App", "first_name");
    assert_eq!(present.issue, FieldIssue::Present);
    assert_eq!(present.fix, FieldFix::default());
    let target = "Inner".to_owned();
    let behind = unmet(&cx, "App", "title");
    assert_eq!(behind.issue, FieldIssue::PresentViaDeref { target });
    assert_eq!(behind.fix, FieldFix::default());
}

// Property: adding a missing field is confirmed exactly when the struct declares its fields by name
//   and has an impl of `HasField` for one of them.
#[test]
fn only_a_deriving_struct_with_named_fields_can_gain_one() {
    let mut cx = program();
    cx.fields.push(("Plain", "title", Named("String")));
    cx.derived.push("Pair");
    for (owner, confirmed) in [("App", true), ("Plain", false), ("Pair", false)] {
        let cause = unmet(&cx, owner, "age");
        assert_eq!(cause.issue, FieldIssue::Missing);
        assert_eq!(cause.fix.confirmed, confirmed, "`{owner}`");
    }
}

// Property: a missing field has the type that the obligation above requires, where there is one,
//   a similar field, and the tag of a tuple's position.
#[test]
fn a_missing_field_has_the_facts_of_its_helps() {
    let mut cx = program();
    cx.required = vec![("HasAge", Symbol("age"), Named("u32"))];
    cx.similar = vec![("frist_name", "first_name")];
    cx.tuples = vec![("Pair", 2)];
    let typed = Field {
        name: "age".to_owned(),
        owner: "App".to_owned(),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            confirmed: true,
            ty: Some(FieldTyText::Writable("u32".to_owned())),
            ..FieldFix::default()
        },
    };
    assert_eq!(unmet(&cx, "App", "age"), typed);
    let mut untyped = typed;
    untyped.fix.ty = None;
    let bound = field_of(Named("App"), Symbol("age"));
    let found = cx.field_cause(bound, None, None);
    assert_eq!(found, Some(FieldLeaf::Field(untyped)));
    let slip = unmet(&cx, "App", "frist_name").fix;
    assert_eq!(slip.similar.as_deref(), Some("first_name"));
    let position = unmet(&cx, "Pair", "1").fix;
    assert_eq!(position.index_tag.as_deref(), Some("Index<1>"));
}

// Property: the type of a missing field says whether its text leaves out a lifetime.
#[test]
fn a_missing_field_says_whether_its_type_omits_a_lifetime() {
    let mut cx = program();
    cx.required = vec![("HasAge", Symbol("age"), Named("&str"))];
    let text = "&str".to_owned();
    let writable = Some(FieldTyText::Writable(text.clone()));
    assert_eq!(unmet(&cx, "App", "age").fix.ty, writable);
    cx.borrowing = vec![Named("&str")];
    let omitted = Some(FieldTyText::OmitsLifetime(text));
    assert_eq!(unmet(&cx, "App", "age").fix.ty, omitted);
}

/// The cause where the field `name` of `owner` has to be `expected`.
fn mismatched(
    cx: &TestFactCx,
    owner: TestTy,
    name: &'static str,
    expected: TestTy,
) -> FieldTypeMismatch {
    let bound = field_of(owner, Symbol(name));
    match cx.field_cause(bound, Some(PARENT), Some(&requiring(bound, expected))) {
        Some(FieldLeaf::FieldTypeMismatch(cause)) => cause,
        found => panic!("`{name}` has another type: {found:?}"),
    }
}

/// The requirement that the `Value` of `bound` is `expected`.
pub fn requiring(bound: TestBound, expected: TestTy) -> ProjectionMismatch<TestFactCx> {
    ProjectionMismatch::<TestFactCx> {
        trait_ref: bound,
        trait_did: bound.trait_name,
        owner: bound.ty,
        assoc_did: "Value",
        alias: GIVEN,
        expected,
    }
}

// Property: with a mismatch, the cause names the type that the struct declares and the required
//   one. A builder's field is named on its struct.
#[test]
fn a_mismatch_names_both_types_on_the_struct() {
    let cx = program();
    let cause = FieldTypeMismatch {
        name: "first_name".to_owned(),
        owner: "App".to_owned(),
        expected: "u8".to_owned(),
        expected_normalized: None,
        actual: "String".to_owned(),
    };
    for owner in [Named("App"), Builder("App")] {
        assert_eq!(mismatched(&cx, owner, "first_name", Named("u8")), cause);
    }
}

// Property: the postconditions of `field_type_mismatch`: the first type on the way that declares
//   the field with the type that is given, then `App` with that type. Without a type that is given,
//   the first declaration counts, and a field without one has no type.
#[test]
fn a_mismatch_is_on_the_type_that_declares_what_is_given() {
    let string_of = |owner| (owner, "title", Named("String"));
    let own = ("App", "title", Named("u8"));
    let unit = ("Inner", "title", Named("Unit"));
    let given = Some(Named("String"));
    let cases = [
        (
            vec![string_of("App"), string_of("Inner")],
            given,
            ("App", "String"),
        ),
        (
            vec![string_of("Inner"), string_of("Core")],
            given,
            ("Inner", "String"),
        ),
        (vec![own, string_of("Core")], given, ("Core", "String")),
        (vec![own, unit], given, ("Inner", "Unit")),
        (vec![own], given, ("App", "String")),
        (vec![], given, ("App", "String")),
        (vec![own, string_of("Inner")], None, ("App", "u8")),
        (vec![], None, ("App", "_")),
    ];
    for (fields, given, expected) in cases {
        let mut settled = vec![(Named("Unit"), Named("String"))];
        settled.extend(given.map(|given| (GIVEN, given)));
        let cx = TestFactCx {
            open: given.map_or(vec![GIVEN], |_| Vec::new()),
            derefs: vec![
                (Named("App"), Named("Inner")),
                (Named("Inner"), Named("Core")),
            ],
            fields,
            settled,
            ..TestFactCx::default()
        };
        let found = mismatched(&cx, Named("App"), "title", Named("u16"));
        let found = (&found.owner[..], &found.actual[..]);
        assert_eq!(found, expected, "{:?} with {given:?}", cx.fields);
    }
}

// Property: a required type that names an associated type keeps that form, with the type that it
//   resolves to beside it. One that the program does not settle has nothing beside it.
#[test]
fn a_required_type_has_its_resolved_form_beside_it() {
    let unit = Named("<App as HasUnitType>::Unit");
    let mut cx = program();
    cx.settled.push((unit, Named("u64")));
    let resolved = mismatched(&cx, Named("App"), "first_name", unit);
    assert_eq!(resolved.expected, "<App as HasUnitType>::Unit");
    assert_eq!(resolved.expected_normalized.as_deref(), Some("u64"));
    cx.open = vec![unit];
    let open = mismatched(&cx, Named("App"), "first_name", unit);
    assert_eq!(open.expected, "<App as HasUnitType>::Unit");
    assert_eq!(open.expected_normalized, None);
}

// Property: a field of a tuple struct is named by its position where its type is another one. A
//   requirement by a position that is not met is no cause here. Neither is one whose tag names no
//   field, or one of another trait, with a mismatch and without.
#[test]
fn a_position_names_a_field_that_is_there() {
    let mut cx = program();
    cx.fields.push(("Pair", "1", Named("u32")));
    cx.settled = vec![(GIVEN, Named("u32"))];
    let cause_of = |bound, is_mismatch: bool| {
        let mismatch = is_mismatch.then(|| requiring(bound, Named("u64")));
        cx.field_cause(bound, Some(PARENT), mismatch.as_ref())
    };
    let by_position = field_of(Named("Pair"), Index(1));
    let expected = FieldTypeMismatch {
        name: "1".to_owned(),
        owner: "Pair".to_owned(),
        expected: "u64".to_owned(),
        expected_normalized: None,
        actual: "u32".to_owned(),
    };
    let expected = Some(FieldLeaf::FieldTypeMismatch(expected));
    assert_eq!(cause_of(by_position, true), expected);
    assert_eq!(cause_of(by_position, false), None);
    let other = TestBound {
        trait_name: "HasFieldMut",
        ..field_of(Named("App"), Symbol("age"))
    };
    for bound in [field_of(Named("App"), Named("Tag")), other] {
        for is_mismatch in [false, true] {
            assert_eq!(cause_of(bound, is_mismatch), None, "{bound:?}");
        }
    }
}
