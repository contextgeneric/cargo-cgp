//! The `help` messages a resolved failure carries: the fixes its causes call for, merged.

use crate::{Group, Grouped, Help, WordGroup};

/// A help of the merged list.
enum Merged {
    /// A help worded whole.
    Whole(String),
    /// A group, with the items its causes add in first-seen order.
    Group {
        group: Group,
        items: Vec<String>,
        word: WordGroup,
    },
}

/// Merge the helps of each cause in `causes`: the helps of one group become one, which sits where
/// the first of its causes opened it and names each item once, and a whole help is listed once. A
/// group of which one cause cannot write its part has none.
///
/// Property: a whole help that a cause lists before a grouped one comes before that group, also
///   when an earlier cause opened the group, unless an earlier cause already listed the whole help.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/causes/README.md` for what merges and when a
/// fix gets no `help`.
pub fn merge_helps(causes: impl IntoIterator<Item = Vec<Help>>) -> Vec<String> {
    let mut merged: Vec<Merged> = Vec::new();
    let mut unwritable: Vec<Group> = Vec::new();
    for helps in causes {
        // The whole helps a cause lists before a grouped one (its near misses, and a missing
        // field's tuple tag) go just before that group, wherever the group sits.
        let mut whole: Vec<String> = Vec::new();
        for help in helps {
            let Grouped { group, item, word } = match help {
                Help::Whole(text) => {
                    whole.push(text);
                    continue;
                }
                Help::Grouped(grouped) => grouped,
                Help::Unwritable(group) => {
                    unwritable.push(group);
                    continue;
                }
            };
            let found = merged.iter().position(
                |seen| matches!(seen, Merged::Group { group: seen, .. } if *seen == group),
            );
            let at = found.unwrap_or_else(|| {
                merged.push(Merged::Group {
                    group,
                    items: Vec::new(),
                    word,
                });
                merged.len() - 1
            });
            let at = insert_whole_before(&mut merged, at, whole.drain(..));
            if let Some(item) = item
                && let Merged::Group { items, .. } = &mut merged[at]
                && !items.contains(&item)
            {
                items.push(item);
            }
        }
        let end = merged.len();
        insert_whole_before(&mut merged, end, whole);
    }
    merged
        .into_iter()
        .filter_map(|help| match help {
            Merged::Whole(text) => Some(text),
            Merged::Group { group, items, word } => {
                (!unwritable.contains(&group)).then(|| word(&group, &items))
            }
        })
        .collect()
}

/// Insert each whole `help` in `texts` that `merged` does not hold yet at index `at`, in order, and
/// return the index the help at `at` moved to.
fn insert_whole_before(
    merged: &mut Vec<Merged>,
    mut at: usize,
    texts: impl IntoIterator<Item = String>,
) -> usize {
    for text in texts {
        let seen = merged
            .iter()
            .any(|help| matches!(help, Merged::Whole(seen) if *seen == text));
        if !seen {
            merged.insert(at, Merged::Whole(text));
            at += 1;
        }
    }
    at
}
