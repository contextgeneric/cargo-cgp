//! The merging of the helps that causes share into one for each group.

use cargo_cgp_cause::{Group, Grouped, Help, merge_helps};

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

// Property: a group has a help exactly when each cause of it can write its part, wherever the one
//   that cannot stands. A whole help and another group stay.
#[test]
fn a_part_that_cannot_be_written_takes_the_help_of_its_group_away() {
    let unwritable = || Help::Unwritable(Group::new("test", "App"));
    let app = || grouped("App", None, "a");
    let rest = || vec![whole("near"), grouped("Other", None, "b")];
    for causes in [
        [vec![unwritable()], vec![app()], rest()],
        [vec![app()], rest(), vec![unwritable()]],
        [rest(), vec![unwritable()], vec![app()]],
        [rest(), vec![], vec![unwritable()]],
    ] {
        assert_eq!(merge_helps(causes), ["near", "Other: b"]);
    }
    assert_eq!(
        merge_helps([vec![app()], rest()]),
        ["App: a", "near", "Other: b"]
    );
}
