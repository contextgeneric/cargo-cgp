//! Tests for the flush's coalescing.
//!
//! Each test builds its buffer by hand over one in-memory source file, so the carets fall on known
//! positions. The rustc-free crates word a block, and their tests pin the wording; these check what
//! the flush decides: which entries become one block, where it sits, and what it carries.

use cargo_cgp_buffer::{BufEntry, ResolvedEntry};
use cargo_cgp_cause::{Cause, ChainNode, DepNode, Subject};
use cargo_cgp_diagnosis_plan::PendingNote;
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_flush::{
    CanGroupCoalescible as _, ChainNodeSet, CoalescedGroups, InsertNote as _, MergedDiag as _,
    RenderBlocks as _,
};
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_plan::COALESCED_SITE_LABEL;
use cargo_cgp_rustc_testing::with_source;
use rustc_errors::codes::E0277;
use rustc_errors::{
    DiagInner, DiagMessage, Level, MultiSpan, Style, Subdiag, Sublevel, Suggestions,
};
use rustc_span::Span;

use crate::flush::support::{LeafCx, causes_of};

/// The source the carets point into: `first` is bytes 8 to 13, `second` 25 to 31, `third` 43 to 48.
const SOURCE: &str = "let a = first();\nlet b = second();\nlet c = third();\n";
const FIRST: (u32, u32) = (8, 13);
const SECOND: (u32, u32) = (25, 31);
const THIRD: (u32, u32) = (43, 48);

/// A failure of `consumer` on `App` bottoming out on a missing field per name in `fields`.
fn failure(consumer: &str, fields: &[&str], class: ResolvedClass) -> Resolved {
    let causes = causes_of(fields.iter().map(|name| {
        let leaf = Leaf::Field(Field {
            name: (*name).to_owned(),
            owner: "App".to_owned(),
            issue: FieldIssue::Missing,
            fix: FieldFix {
                confirmed: true,
                ..FieldFix::default()
            },
        });
        Cause::<RealLeaf> {
            paths: vec![vec![
                ChainNode::<RealLeaf>::Hop(DepNode::Consumer {
                    trait_ref: consumer.to_owned(),
                    subject: Subject::Type("App".to_owned()),
                    is_context: true,
                }),
                ChainNode::<RealLeaf>::Leaf(leaf.clone()),
            ]],
            leaf,
        }
    }));
    Resolved {
        growing: None,
        context: "App".to_owned(),
        consumers: vec![consumer.to_owned()],
        class,
        subject_is_context: true,
        causes,
    }
}

/// An error with `message` at the primary `caret`.
fn error(message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.code = Some(E0277);
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// A plain buffered diagnostic.
fn plain(message: &str, caret: Span) -> BufEntry {
    BufEntry::Plain(Box::new(error(message, caret)))
}

/// A sub-diagnostic at `level` saying `text`.
fn child(level: Sublevel, text: &str) -> Subdiag {
    Subdiag {
        level,
        messages: vec![(DiagMessage::Str(text.to_owned().into()), Style::NoStyle)],
        span: MultiSpan::new(),
    }
}

/// A buffered resolution of `consumer`, headed by its name, with one `help` already attached.
fn resolution(consumer: &str, fields: &[&str], caret: Span, coalescible: bool) -> BufEntry {
    let resolved = failure(consumer, fields, ResolvedClass::Consumer(ConsumerFailure));
    let note = PendingNote {
        growing: None,
        causes: resolved.causes.iter().cloned().collect(),
        header_leaf: None,
    };
    let mut diag = error(consumer, caret);
    diag.children.push(child(Sublevel::Help, "a fix"));
    BufEntry::Resolved(Box::new(ResolvedEntry {
        coalescible,
        resolved,
        note,
        original: error("as rustc built it", caret),
        diag,
    }))
}

/// The text of a message list, joined.
fn text(messages: &[(DiagMessage, Style)]) -> String {
    messages
        .iter()
        .map(|(message, _)| match message {
            DiagMessage::Str(text) => text.to_string(),
            other => panic!("expected a plain message, got {other:?}"),
        })
        .collect()
}

/// The coalescible resolutions of `buffer`, grouped by the causes they share.
fn coalesced_groups(buffer: &[BufEntry]) -> CoalescedGroups {
    LeafCx.coalesced_groups(buffer)
}

/// The buffer rendered by the flush, with every group as `coalesced_groups` finds it.
fn blocks(buffer: &[BufEntry]) -> Vec<DiagInner> {
    LeafCx.render_blocks(buffer, &coalesced_groups(buffer))
}

// Property: for all buffers, the groups partition exactly the coalescible resolutions by shared
// cause, in buffer order, and `group_of` agrees with them. A plain entry and a resolution that
// never coalesces belong to no group, even when it shares a cause.
#[test]
fn only_coalescible_resolutions_are_grouped() {
    with_source(SOURCE, |_, span| {
        let caret = span(FIRST);
        let buffer = [
            plain("an unrelated error", caret),
            resolution("CanFoo", &["name"], caret, true),
            resolution("CanKept", &["name"], caret, false),
            resolution("CanBar", &["name"], caret, true),
            resolution("CanBaz", &["age"], caret, true),
        ];

        let groups = coalesced_groups(&buffer);

        assert_eq!(groups.groups, [vec![1, 3], vec![4]]);
        assert_eq!(groups.group_of.get(&1), Some(&0));
        assert_eq!(groups.group_of.get(&3), Some(&0));
        assert_eq!(groups.group_of.get(&4), Some(&1));
        assert_eq!(groups.group_of.len(), 3);
    });
}

// Property: for all buffers, a group of several is one block at its first member's position, and
// every other entry keeps its place in the buffer's order.
#[test]
fn a_group_is_one_block_at_its_first_members_position() {
    with_source(SOURCE, |_, span| {
        let buffer = [
            plain("before", span(FIRST)),
            resolution("CanFoo", &["name"], span(SECOND), true),
            plain("between", span(FIRST)),
            resolution("CanBar", &["name"], span(THIRD), true),
            plain("after", span(FIRST)),
        ];

        let emitted = blocks(&buffer);

        assert_eq!(emitted.len(), 4, "the two members become one block");
        assert_eq!(text(&emitted[0].messages), "before");
        assert_eq!(emitted[1].span.primary_span(), Some(span(SECOND)));
        assert_eq!(text(&emitted[2].messages), "between");
        assert_eq!(text(&emitted[3].messages), "after");
    });
}

// Property: a group of one, and a resolution that never coalesces, each emit their own header with
// their note rendered ahead of their `help`s.
#[test]
fn a_block_of_its_own_keeps_its_header_with_the_note_before_the_help() {
    with_source(SOURCE, |_, span| {
        let buffer = [
            resolution("CanFoo", &["name"], span(FIRST), true),
            resolution("CanKept", &["name"], span(SECOND), false),
        ];

        let emitted = blocks(&buffer);

        assert_eq!(
            emitted.len(),
            2,
            "a resolution that never coalesces stays apart"
        );
        for (block, header) in emitted.iter().zip(["CanFoo", "CanKept"]) {
            assert_eq!(text(&block.messages), header);
            let levels: Vec<Sublevel> = block.children.iter().map(|child| child.level).collect();
            assert_eq!(levels, [Sublevel::Note, Sublevel::Help], "for {header}");
        }
    });
}

// Property: a merged block's caret is its member written first in the source, whatever the buffer
// order, and every other member's site is labelled `COALESCED_SITE_LABEL`.
#[test]
fn a_merged_block_points_at_the_site_written_first() {
    with_source(SOURCE, |_, span| {
        let buffer = [
            resolution("CanBar", &["name"], span(THIRD), true),
            resolution("CanFoo", &["name"], span(FIRST), true),
        ];

        let emitted = blocks(&buffer);

        assert_eq!(emitted.len(), 1);
        assert_eq!(emitted[0].span.primary_span(), Some(span(FIRST)));
        let also_required: Vec<Span> = emitted[0]
            .span
            .span_labels()
            .into_iter()
            .filter(|label| {
                matches!(&label.label, Some(DiagMessage::Str(text)) if text == COALESCED_SITE_LABEL)
            })
            .map(|label| label.span)
            .collect();
        assert_eq!(also_required, [span(THIRD)]);
    });
}

// Property (the part on suggestions assumed from
// `cgp-knowledge-base/cargo-cgp/implementation/emitter/merging.md`'s list of what a merged block
// holds): a merged block states the shared cause once, in a headline and one note naming every
// member's consumer, followed by the fix; rustc's own children and suggestions go.
#[test]
fn a_merged_block_states_the_cause_once_and_names_every_consumer() {
    with_source(SOURCE, |_, span| {
        let first = failure(
            "CanFoo",
            &["name"],
            ResolvedClass::Consumer(ConsumerFailure),
        );
        let second = failure(
            "CanBar",
            &["name"],
            ResolvedClass::Consumer(ConsumerFailure),
        );
        let mut with_children = error("CanFoo", span(FIRST));
        with_children
            .children
            .push(child(Sublevel::Note, "rustc's own note"));
        with_children.suggestions = Suggestions::Disabled;
        let other = error("CanBar", span(SECOND));

        let merged = LeafCx.merged_diag(
            &[&first, &second],
            &[&with_children, &other],
            &mut ChainNodeSet::new(),
        );

        let headline = text(&merged.messages);
        assert!(
            headline.contains("`name`"),
            "the headline states the cause: {headline}"
        );
        let children: Vec<(Sublevel, String)> = merged
            .children
            .iter()
            .map(|child| (child.level, text(&child.messages)))
            .collect();
        let notes: Vec<&String> = children
            .iter()
            .filter(|(level, _)| *level == Sublevel::Note)
            .map(|(_, text)| text)
            .collect();
        assert_eq!(notes.len(), 1, "one note folds every chain: {children:?}");
        assert!(
            notes[0].contains("CanFoo") && notes[0].contains("CanBar"),
            "{}",
            notes[0]
        );
        assert!(!notes[0].contains("rustc's own note"));
        assert!(matches!(&merged.suggestions, Suggestions::Enabled(found) if found.is_empty()));
        assert_eq!(
            children.last().map(|(level, _)| *level),
            Some(Sublevel::Help)
        );
    });
}

// Property: a merged block states the underived fields of one struct as the one fix they are, with
// one `help`, also when its members reach different fields (`coalesce_underived_fields`'s doc).
#[test]
fn a_merged_block_states_underived_fields_as_one_fix() {
    with_source(SOURCE, |_, span| {
        let underived = |consumer: &str, fields: &[&str]| {
            let mut resolved = failure(consumer, fields, ResolvedClass::Consumer(ConsumerFailure));
            let causes = resolved.causes.iter().cloned().map(|mut cause| {
                if let Leaf::Field(field) = &mut cause.leaf {
                    field.issue = FieldIssue::Present;
                }
                cause
            });
            resolved.causes = causes_of(causes);
            resolved
        };

        let merged = LeafCx.merged_diag(
            &[
                &underived("CanFoo", &["name"]),
                &underived("CanBar", &["name", "age"]),
            ],
            &[
                &error("CanFoo", span(FIRST)),
                &error("CanBar", span(SECOND)),
            ],
            &mut ChainNodeSet::new(),
        );

        assert_eq!(
            text(&merged.messages),
            "[CGP-E001] `HasField` not derived for fields `name` and `age` of `App`"
        );
        let helps: Vec<String> = merged
            .children
            .iter()
            .filter(|child| child.level == Sublevel::Help)
            .map(|child| text(&child.messages))
            .collect();
        assert_eq!(helps, ["add `#[derive(HasField)]` to `App`"]);
    });
}

// Property: a merged block says that a lookup grows exactly when that of a member does, once, for
//   the first such member, between the note on the causes and the fixes. Its other parts stay the
//   same.
#[test]
fn a_merged_block_says_once_that_a_lookup_grows() {
    with_source(SOURCE, |_, span| {
        let children = |growing: [Option<&str>; 3]| -> Vec<(Sublevel, String)> {
            let members = ["CanFoo", "CanBar", "CanBaz"].iter().zip(growing);
            let members: Vec<Resolved> = members
                .map(|(consumer, growing)| Resolved {
                    growing: growing.map(str::to_owned),
                    ..failure(
                        consumer,
                        &["name"],
                        ResolvedClass::Consumer(ConsumerFailure),
                    )
                })
                .collect();
            let diags = [FIRST, SECOND, THIRD].map(|place| error("a header", span(place)));
            let members: Vec<&Resolved> = members.iter().collect();
            let diags: Vec<&DiagInner> = diags.iter().collect();
            let merged = LeafCx.merged_diag(&members, &diags, &mut ChainNodeSet::new());
            let children = merged.children.iter();
            children
                .map(|child| (child.level, text(&child.messages)))
                .collect()
        };
        let mut expected = children([None; 3]);
        assert_eq!(expected.len(), 2);
        let note = "the lookup also grows at every step (`CanShow<Vec<u8>>`, …)";
        expected.insert(1, (Sublevel::Note, note.to_owned()));
        let (vec, option) = (Some("CanShow<Vec<u8>>"), Some("CanShow<Option<u8>>"));
        for growing in [[vec, None, None], [None, vec, None], [None, vec, option]] {
            assert_eq!(children(growing), expected, "{growing:?}");
        }
    });
}

/// A buffered resolution that fails `consumer` through `shared` on a missing field.
fn through_shared(consumer: &str, shared: &str, caret: Span, coalescible: bool) -> BufEntry {
    let mut resolved = failure(
        consumer,
        &["name"],
        ResolvedClass::Consumer(ConsumerFailure),
    );
    let causes = causes_of(resolved.causes.iter().cloned().map(|mut cause| {
        cause.paths[0].insert(
            1,
            ChainNode::<RealLeaf>::Hop(DepNode::Consumer {
                trait_ref: shared.to_owned(),
                subject: Subject::Type("App".to_owned()),
                is_context: true,
            }),
        );
        cause
    }));
    resolved.causes = causes;
    let note = PendingNote {
        growing: None,
        causes: resolved.causes.iter().cloned().collect(),
        header_leaf: None,
    };
    BufEntry::Resolved(Box::new(ResolvedEntry {
        coalescible,
        resolved,
        note,
        original: error("as rustc built it", caret),
        diag: error(consumer, caret),
    }))
}

// Property: for all buffers, the subtrees drawn so far are shared across blocks in emission order,
// so a later block `(*)`-elides a subtree an earlier one showed.
#[test]
fn a_later_block_elides_what_an_earlier_one_drew() {
    with_source(SOURCE, |_, span| {
        let buffer = [
            through_shared("CanFoo", "CanShared", span(FIRST), false),
            through_shared("CanBar", "CanShared", span(SECOND), false),
        ];

        let emitted = blocks(&buffer);

        let notes: Vec<String> = emitted
            .iter()
            .map(|block| text(&block.children[0].messages))
            .collect();
        assert!(!notes[0].contains("(*)"), "{}", notes[0]);
        assert!(notes[1].contains("CanShared"), "{}", notes[1]);
        assert!(notes[1].contains("(*)"), "{}", notes[1]);
    });
}

// Property: for all buffers, a coalescible resolution that shares its cause with no other, and a
// merged block, also elide the subtree that an earlier block showed (`render_blocks`'s doc). Each
// `CanShared` line is then marked, while a block that ignored the earlier one would draw the first
// of them in full.
#[test]
fn a_coalescible_block_elides_what_an_earlier_one_drew() {
    with_source(SOURCE, |_, span| {
        let earlier = || through_shared("CanFoo", "CanShared", span(FIRST), false);
        let lone = [
            earlier(),
            through_shared("CanBar", "CanShared", span(SECOND), true),
        ];
        let merged = [
            earlier(),
            through_shared("CanBar", "CanShared", span(SECOND), true),
            through_shared("CanBaz", "CanShared", span(THIRD), true),
        ];

        for (buffer, heads) in [(&lone[..], 1), (&merged[..], 2)] {
            let emitted = blocks(buffer);

            assert_eq!(emitted.len(), 2);
            let note = text(&emitted[1].children[0].messages);
            let shared: Vec<&str> = note
                .lines()
                .filter(|line| line.contains("CanShared"))
                .collect();
            assert_eq!(shared.len(), heads, "{note}");
            assert!(shared.iter().all(|line| line.ends_with("(*)")), "{note}");
        }
    });
}

// Property: for all diagnostics, `insert_note` puts the note ahead of the first `help`, and last
// when there is none, and leaves every other child in order.
#[test]
fn a_note_goes_ahead_of_the_first_help() {
    with_source(SOURCE, |_, span| {
        let resolved = failure(
            "CanFoo",
            &["name"],
            ResolvedClass::Consumer(ConsumerFailure),
        );
        let note = PendingNote {
            growing: None,
            causes: resolved.causes.iter().cloned().collect(),
            header_leaf: None,
        };

        let mut with_help = error("header", span(FIRST));
        with_help.children = vec![
            child(Sublevel::Note, "kept"),
            child(Sublevel::Help, "a fix"),
            child(Sublevel::Help, "another"),
        ];
        LeafCx.insert_note(&mut with_help, &note, &mut ChainNodeSet::new());
        let order: Vec<Sublevel> = with_help.children.iter().map(|child| child.level).collect();
        assert_eq!(
            order,
            [
                Sublevel::Note,
                Sublevel::Note,
                Sublevel::Help,
                Sublevel::Help
            ]
        );
        assert_eq!(text(&with_help.children[0].messages), "kept");
        assert_eq!(text(&with_help.children[2].messages), "a fix");

        let mut no_help = error("header", span(FIRST));
        LeafCx.insert_note(&mut no_help, &note, &mut ChainNodeSet::new());
        assert_eq!(no_help.children.len(), 1);
        assert_eq!(no_help.children[0].level, Sublevel::Note);
    });
}
