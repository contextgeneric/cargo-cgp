//! The causes that a variant of an enum is, over a program given as lists.

use cargo_cgp_data::{
    CanNameDataCause as _, DataLeaf, MissingVariant, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted,
};
use cargo_cgp_partial::Marker::{Nothing, Optional, Other, Present, Void};
use cargo_cgp_partial::PartialKind::{Builder, Extractor, MutExtractor, RefExtractor};

use super::fact_cx::TestTy::{self, Named, Partial, Symbol};
use super::fact_cx::{TestFactCx, bound, mismatch};

/// The extractor of `Shape`.
const EXTRACTOR: TestTy = Partial(Extractor, "Shape");

/// A program where `Shape` has an extractor that has ruled `Circle` out, and an impl of
/// `FromVariant` for some variant.
fn program() -> TestFactCx {
    TestFactCx {
        members: vec![("Circle", Void), ("Square", Present)],
        similar: vec![("Shape", "circle", "Circle")],
        impls: vec![("FromVariant", "Shape")],
        payloads: vec![(Symbol("Circle"), Named("u8"))],
        ..TestFactCx::default()
    }
}

/// The cause that `Shape` lacks the variant `name`.
fn missing(name: &str, similar: Option<&str>) -> DataLeaf {
    DataLeaf::MissingVariant(MissingVariant {
        name: name.to_owned(),
        owner: "Shape".to_owned(),
        similar: similar.map(str::to_owned),
    })
}

// Property: an extraction names a variant that the enum lacks, and one that the extractor has ruled
//   out, whichever way the extractor holds the enum.
#[test]
fn an_extraction_names_a_variant_that_is_not_there() {
    let cx = program();
    let twice = DataLeaf::VariantAlreadyExtracted(VariantAlreadyExtracted {
        name: "Circle".to_owned(),
        owner: "Shape".to_owned(),
    });
    for kind in [Extractor, RefExtractor, MutExtractor] {
        let extract = |name| {
            let extract = bound(Partial(kind, "Shape"), "ExtractField", Symbol(name));
            cx.data_cause(extract, None, None)
        };
        assert_eq!(extract("Circle").as_ref(), Some(&twice), "{kind:?}");
        assert_eq!(extract("circle"), Some(missing("circle", Some("Circle"))));
        assert_eq!(extract("Oval"), Some(missing("Oval", None)));
    }
}

// Property: an extraction has no cause for a variant in any state but ruled out, on a type that is
//   no extractor, and for a tag that names none.
#[test]
fn an_extraction_that_the_state_does_not_explain_is_passed_on() {
    let mut cx = program();
    for state in [Present, Nothing, Optional, Other] {
        cx.members = vec![("Circle", state)];
        let extract = bound(EXTRACTOR, "ExtractField", Symbol("Circle"));
        assert_eq!(cx.data_cause(extract, None, None), None, "{state:?}");
    }
    for (owner, tag) in [
        (Named("Shape"), Symbol("Oval")),
        (Partial(Builder, "Shape"), Symbol("Oval")),
        (EXTRACTOR, Named("u8")),
    ] {
        let extract = bound(owner, "ExtractField", tag);
        assert_eq!(cx.data_cause(extract, None, None), None, "{extract:?}");
    }
}

// Property: the end of a match names the variants that are left, in the order of their
//   declarations, and has no cause without one.
#[test]
fn the_end_of_a_match_names_the_variants_that_are_left() {
    let mut cx = program();
    cx.members.push(("Oval", Present));
    let end = |owner| bound(owner, "FinalizeExtract", owner);
    let expected = DataLeaf::VariantsNotExtracted(VariantsNotExtracted {
        names: ["Square", "Oval"].map(str::to_owned).to_vec(),
        owner: "Shape".to_owned(),
    });
    let found = cx.data_cause(end(EXTRACTOR), None, None);
    assert_eq!(found, Some(expected));
    for owner in [Named("Shape"), Partial(Builder, "Shape")] {
        assert_eq!(cx.data_cause(end(owner), None, None), None, "{owner:?}");
    }
    cx.members = vec![("Circle", Void)];
    assert_eq!(cx.data_cause(end(EXTRACTOR), None, None), None);
}

// Property: a payload of another type names both, with `_` for one that the program does not
//   settle, whether the enum has an impl of the trait or not.
#[test]
fn a_payload_of_another_type_names_both() {
    let mut cx = program();
    for (variant, actual) in [("Circle", "u8"), ("Oval", "_")] {
        let build = bound(Named("Shape"), "FromVariant", Symbol(variant));
        let mismatch = mismatch(build, "Value", Named("u64"));
        let expected = DataLeaf::VariantTypeMismatch(VariantTypeMismatch {
            name: variant.to_owned(),
            owner: "Shape".to_owned(),
            expected: "u64".to_owned(),
            actual: actual.to_owned(),
        });
        let found = cx.data_cause(build, None, Some(&mismatch));
        assert_eq!(found, Some(expected), "`{variant}`");
        cx.impls.clear();
    }
}

// Property: a variant is missing where the enum has an impl for another one. Without an impl, the
//   enum lacks the trait. A tag that names no variant has no cause either way.
#[test]
fn a_built_variant_is_missing_where_another_can_be_built() {
    let mut cx = program();
    let build = |tag| bound(Named("Shape"), "FromVariant", tag);
    let slip = missing("circle", Some("Circle"));
    let found = cx.data_cause(build(Symbol("circle")), None, None);
    assert_eq!(found, Some(slip));
    assert_eq!(cx.data_cause(build(Named("u8")), None, None), None);
    cx.impls.clear();
    let found = cx.data_cause(build(Symbol("circle")), None, None);
    assert!(
        matches!(found, Some(DataLeaf::DataTraitUnimplemented(_))),
        "{found:?}"
    );
    assert_eq!(cx.data_cause(build(Named("u8")), None, None), None);
}
