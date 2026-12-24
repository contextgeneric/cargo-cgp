//! Tests for the words that name a partial value.

use cargo_cgp_partial::{PartialKind, PartialValue};

// Property: a partial value is named in words by its target and the members it holds set, optional,
//   or extracted, never by its generated type (`PartialValue::describe`'s doc).
#[test]
fn a_partial_value_is_named_in_words() {
    let builder = |marked: &[&str], optional: &[&str]| PartialValue {
        kind: PartialKind::Builder,
        target: "Person".to_owned(),
        marked: marked.iter().map(|name| (*name).to_owned()).collect(),
        optional: optional.iter().map(|name| (*name).to_owned()).collect(),
    };
    assert_eq!(
        builder(&[], &[]).describe(),
        "the builder of `Person` with no field set"
    );
    assert_eq!(
        builder(&["first_name"], &[]).describe(),
        "the builder of `Person` with `first_name` set"
    );
    assert_eq!(
        builder(&["first_name"], &["last_name"]).describe(),
        "the builder of `Person` with `first_name` set and `last_name` optional"
    );
    let extractor = |kind, marked: &[&str]| PartialValue {
        kind,
        target: "Shape".to_owned(),
        marked: marked.iter().map(|name| (*name).to_owned()).collect(),
        optional: Vec::new(),
    };
    assert_eq!(
        extractor(PartialKind::Extractor, &[]).describe(),
        "the extractor of `Shape`"
    );
    assert_eq!(
        extractor(PartialKind::Extractor, &["Circle"]).describe(),
        "the extractor of `Shape` with `Circle` ruled out"
    );
    assert_eq!(
        extractor(PartialKind::RefExtractor, &["Circle"]).describe(),
        "the reference extractor of `Shape` with `Circle` ruled out"
    );
}
