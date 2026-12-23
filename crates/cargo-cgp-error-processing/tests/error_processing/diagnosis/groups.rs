//! The groups that causes share: their merging into one `help`, and the names of their kinds.

use std::collections::{BTreeMap, BTreeSet};

use cargo_cgp_error_processing::{
    DeriveFix, Group, Grouped, Help, KeySegmentFix, NilPayloadFix, PayloadFix, fixes_for,
    merge_helps, shared_lead,
};

use super::*;

/// A help of the group `owner` that adds `item`.
fn grouped(owner: &str, detail: Option<&str>, item: &str) -> Help {
    Help::Grouped(Grouped {
        group: Group {
            kind: "test",
            owner: owner.to_owned(),
            detail: detail.map(str::to_owned),
        },
        item: Some(item.to_owned()),
        word: |group, items| format!("{}: {}", group.owner, items.join(" ")),
    })
}

/// A help worded whole.
fn whole(text: &str) -> Help {
    Help::Whole(text.to_owned())
}

// Property: every help that a cause lists is in the merged list once, and a whole help that a cause
//   lists before a grouped one comes before that group, also when an earlier cause opened the
//   group, unless an earlier cause already listed the whole help (`merge_helps`'s doc). Checked for
//   every sequence of three causes over these lists of helps.
#[test]
fn a_whole_help_comes_before_the_group_its_cause_lists_after_it() {
    let lists: [&[&str]; 6] = [
        &[],
        &["near"],
        &["App"],
        &["near", "App"],
        &["far", "App"],
        &["far", "near", "App"],
    ];
    for first in lists {
        for second in lists {
            for third in lists {
                check_merged_order([first, second, third]);
            }
        }
    }
}

/// Check the property above for `causes`, where `App` names the one group and any other name is a
/// whole help.
fn check_merged_order(causes: [&[&str]; 3]) {
    let help = |name: &&str| match *name {
        "App" => grouped("App", None, "item"),
        text => whole(text),
    };
    let merged = merge_helps(causes.map(|cause| cause.iter().map(help).collect()));
    let place = |name: &str| {
        let places: Vec<usize> = (0..merged.len())
            .filter(|at| merged[*at].starts_with(name))
            .collect();
        assert_eq!(places.len(), 1, "`{name}` of {causes:?} in {merged:?}");
        places[0]
    };
    for (at, cause) in causes.iter().enumerate() {
        let places: Vec<usize> = cause.iter().map(|name| place(name)).collect();
        // Each list names its whole helps before the group.
        let Some((group, near_misses)) = places.split_last().filter(|_| cause.contains(&"App"))
        else {
            continue;
        };
        for (name, near_miss) in cause.iter().zip(near_misses) {
            let listed_before = causes[..at].iter().any(|earlier| earlier.contains(name));
            assert!(
                listed_before || near_miss < group,
                "`{name}` of cause {at} in {causes:?} gives {merged:?}"
            );
        }
    }
}

// Concern: a whole help that an earlier cause listed after the group could be listed twice, once
//   before the group for the later cause.
// Handled: a whole help is listed once, where the first cause that names it put it.
#[test]
fn a_whole_help_that_an_earlier_cause_listed_keeps_its_place() {
    assert_eq!(
        merge_helps([
            vec![grouped("App", None, "a")],
            vec![whole("near")],
            vec![whole("near"), grouped("App", None, "b")],
        ]),
        ["App: a b", "near"]
    );
}

// Property: two helps merge exactly when their groups are equal in the kind, the owner, and the
//   detail, and a repeated item is named once (`Group`'s and `merge_helps`'s docs).
#[test]
fn only_helps_of_equal_groups_merge() {
    let other_kind = match grouped("App", None, "d") {
        Help::Grouped(help) => Help::Grouped(Grouped {
            group: Group {
                kind: "other",
                ..help.group
            },
            ..help
        }),
        whole => whole,
    };
    assert_eq!(
        merge_helps([
            vec![grouped("App", None, "a")],
            vec![grouped("Other", None, "b")],
            vec![grouped("App", Some("Shape"), "c")],
            vec![other_kind],
            vec![grouped("App", None, "a"), grouped("App", None, "e")],
        ]),
        ["App: a e", "Other: b", "App: c", "App: d"]
    );
}

/// One leaf for each group that a help or a headline states, and the two pairs that share one.
fn leaves_with_groups() -> [Leaf; 9] {
    [
        Leaf::Field(Field {
            name: "name".to_owned(),
            owner: "App".to_owned(),
            issue: FieldIssue::Missing,
            fix: cargo_cgp_error_processing::FieldFix {
                confirmed: true,
                ..Default::default()
            },
        }),
        field_leaf("name", "App", FieldIssue::Present),
        Leaf::UnderivedFields(cargo_cgp_error_processing::UnderivedFields {
            names: vec!["name".to_owned(), "age".to_owned()],
            owner: "App".to_owned(),
        }),
        Leaf::MissingWiring(MissingWiring {
            component: "GreeterComponent".to_owned(),
            owner: "App".to_owned(),
            similar: NearMiss::default(),
            routing: RoutingFix::default(),
        }),
        Leaf::MissingRedirectWiring(MissingRedirectWiring {
            path: "@app.GreeterComponent".to_owned(),
            context: "App".to_owned(),
            similar: NearMiss::default(),
            segment: KeySegmentFix::default(),
            nil_payload: NilPayloadFix::default(),
        }),
        Leaf::MissingDispatchEntry(MissingDispatchEntry {
            key: "String".to_owned(),
            table: "Handlers".to_owned(),
        }),
        Leaf::DataTraitUnimplemented(DataTraitUnimplemented {
            owner: "Shape".to_owned(),
            trait_name: "HasFields".to_owned(),
            derive: DeriveFix(Some("HasFields".to_owned())),
        }),
        Leaf::PayloadWithoutTrait(PayloadWithoutTrait {
            payload: "Square".to_owned(),
            variant: "Square".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: Some("Shape".to_owned()),
            fix: PayloadFix { local: true },
        }),
        Leaf::FieldlessVariant(FieldlessVariant {
            variant: "Empty".to_owned(),
            trait_name: "HasArea".to_owned(),
            owner: Some("Shape".to_owned()),
        }),
    ]
}

// Property: no two kinds of group share a name, and every cause of one kind words the group alike
//   (`Group::kind`'s and `Grouped`'s docs). Two kinds are told apart by the text they give one
//   group.
#[test]
fn each_kind_of_group_has_a_name_and_a_wording_of_its_own() {
    let mut wordings: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for leaf in leaves_with_groups() {
        let helps = fixes_for(&leaf).into_iter().filter_map(|help| match help {
            Help::Grouped(help) => Some(help),
            Help::Whole(_) => None,
        });
        for Grouped { group, word, .. } in helps.chain(shared_lead(&leaf)) {
            let samples = [None, Some("Detail".to_owned())]
                .into_iter()
                .flat_map(|detail| {
                    let sample = Group {
                        kind: group.kind,
                        owner: "Owner".to_owned(),
                        detail,
                    };
                    [1, 2, 6].map(|count| {
                        let items: Vec<String> =
                            (0..count).map(|item| format!("item{item}")).collect();
                        word(&sample, &items)
                    })
                });
            let text = samples.collect::<Vec<_>>().join("\n");
            wordings.entry(group.kind).or_default().insert(text);
        }
    }
    let texts: BTreeSet<&String> = wordings.values().flatten().collect();
    assert_eq!(wordings.len(), 12, "each kind is reached: {wordings:?}");
    assert_eq!(texts.len(), 12, "one wording for each kind: {wordings:?}");
    assert!(
        wordings.values().all(|texts| texts.len() == 1),
        "{wordings:?}"
    );
}
