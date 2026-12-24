//! Coalescing underived-field causes, over hand-built `Cause` values.

use cargo_cgp_error_processing::{Leaf, coalesce_underived_fields};
use cargo_cgp_fields::{Field, FieldIssue, UnderivedFields};

use super::support::{Cause, ChainNode, describe_cause, field_leaf, fix_help_messages, trait_hop};

/// A cause whose single path is `HasFields` hop → the field leaf, with the given issue.
fn field_cause(name: &str, owner: &str, issue: FieldIssue) -> Cause {
    let leaf = field_leaf(name, owner, issue);
    Cause {
        paths: vec![vec![
            trait_hop("HasFields", owner),
            ChainNode::Leaf(leaf.clone()),
        ]],
        leaf,
    }
}

// Property: for all sets of underived fields on one struct, `coalesce_underived_fields` merges them
//   into one cause that keeps every field's path, with one lead naming every field and one derive
//   `help` (its doc).
#[test]
fn two_underived_fields_on_one_struct_become_one_cause() {
    let causes = vec![
        field_cause("height", "Rectangle", FieldIssue::Present),
        field_cause("width", "Rectangle", FieldIssue::Present),
    ];

    let coalesced = coalesce_underived_fields(&causes);

    assert_eq!(coalesced.len(), 1);
    let Leaf::UnderivedFields(UnderivedFields { names, owner }) = &coalesced[0].leaf else {
        panic!(
            "expected an UnderivedFields leaf, got {:?}",
            coalesced[0].leaf
        );
    };
    assert_eq!(names, &["height".to_owned(), "width".to_owned()]);
    assert_eq!(owner, "Rectangle");
    // The merged cause keeps every field's path, so the graph still branches to each per-field
    // leaf.
    assert_eq!(coalesced[0].paths.len(), 2);
    // One lead, listing both fields; one derive help, naming the one fix.
    assert_eq!(
        describe_cause(&coalesced[0].leaf),
        "`HasField` not derived for fields `height` and `width` of `Rectangle`"
    );
    assert_eq!(
        fix_help_messages(&coalesced),
        vec!["add `#[derive(HasField)]` to `Rectangle`".to_owned()]
    );
}

// Property: a lone underived field is left as it is, keeping its single-field wording
//   (`coalesce_underived_fields`'s doc).
#[test]
fn a_lone_underived_field_keeps_its_single_field_wording() {
    let causes = vec![field_cause("name", "App", FieldIssue::Present)];
    let coalesced = coalesce_underived_fields(&causes);
    assert_eq!(coalesced, causes);
}

// Property: missing fields are never coalesced, since each is its own fix
//   (`coalesce_underived_fields`'s doc).
#[test]
fn genuinely_missing_fields_are_never_coalesced() {
    // A struct missing several fields needs several fixes (one per field), and a fieldless
    // struct's derive (which emits no impls) reads as missing fields, so both stay apart.
    let causes = vec![
        field_cause("height", "Rectangle", FieldIssue::Missing),
        field_cause("width", "Rectangle", FieldIssue::Missing),
    ];
    let coalesced = coalesce_underived_fields(&causes);
    assert_eq!(coalesced, causes);
}

// Property: underived fields on different structs stay apart, since they are different fixes
//   (`coalesce_underived_fields`'s doc).
#[test]
fn underived_fields_on_different_structs_stay_apart() {
    let causes = vec![
        field_cause("height", "Rectangle", FieldIssue::Present),
        field_cause("radius", "Circle", FieldIssue::Present),
    ];
    let coalesced = coalesce_underived_fields(&causes);
    assert_eq!(coalesced, causes);
}

// Property: only the underived fields of a struct merge, the merged cause takes its first member's
//   position, and a missing field beside them stays its own cause (`coalesce_underived_fields`'s
//   doc).
#[test]
fn an_underived_group_beside_a_missing_field_coalesces_only_the_group() {
    let causes = vec![
        field_cause("height", "Rectangle", FieldIssue::Present),
        field_cause("depth", "Rectangle", FieldIssue::Missing),
        field_cause("width", "Rectangle", FieldIssue::Present),
    ];

    let coalesced = coalesce_underived_fields(&causes);

    assert_eq!(coalesced.len(), 2);
    // The merged group takes the position of its first member.
    assert!(matches!(&coalesced[0].leaf, Leaf::UnderivedFields(_)));
    assert!(matches!(
        &coalesced[1].leaf,
        Leaf::Field(Field {
            issue: FieldIssue::Missing,
            ..
        })
    ));
}
