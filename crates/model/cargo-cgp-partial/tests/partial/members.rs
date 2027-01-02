use cargo_cgp_partial::{Marker, PartialKind, PartialMembers, PartialValue};

/// The members `a`, `b`, `c`, `d`, and `e`, one in each state.
fn one_in_each_state() -> PartialMembers {
    let states = [
        ("a", Marker::Present),
        ("b", Marker::Nothing),
        ("c", Marker::Void),
        ("d", Marker::Optional),
        ("e", Marker::Other),
    ];
    PartialMembers(
        states
            .map(|(name, marker)| (name.to_owned(), marker))
            .into(),
    )
}

// Property: a builder names the members that are set, and the optional ones apart, and an extractor
//   of each kind the members that are ruled out alone.
#[test]
fn a_value_names_the_members_that_its_kind_marks() {
    for (kind, marked, optional) in [
        (PartialKind::Builder, "a", Some("d")),
        (PartialKind::Extractor, "c", None),
        (PartialKind::RefExtractor, "c", None),
        (PartialKind::MutExtractor, "c", None),
    ] {
        let expected = PartialValue {
            kind,
            target: "Person".to_owned(),
            marked: vec![marked.to_owned()],
            optional: optional.map(str::to_owned).into_iter().collect(),
        };
        let value = one_in_each_state().value(kind, "Person".to_owned());
        assert_eq!(value, expected, "{kind:?}");
    }
}
