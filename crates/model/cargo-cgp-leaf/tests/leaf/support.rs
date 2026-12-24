//! Builders for the values several test modules construct by hand, and short names for the chain's
//! types over [`Leaf`].

use cargo_cgp_cause::{DepNode, Subject};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_leaf::{Leaf, RealLeaf};

/// A node of a chain that ends at a [`Leaf`].
pub type ChainNode = cargo_cgp_cause::ChainNode<RealLeaf>;

/// A cause over [`Leaf`].
pub type Cause = cargo_cgp_cause::Cause<RealLeaf>;

/// The leaf for `owner`'s `name` field, in the given state.
/// A missing field gets the usual fix: its struct derives `HasField` for its other fields, so
/// adding the field is confirmed, with no stated type.
pub fn field_leaf(name: &str, owner: &str, issue: FieldIssue) -> Leaf {
    let fix = FieldFix {
        confirmed: issue == FieldIssue::Missing,
        ..FieldFix::default()
    };
    Leaf::Field(Field {
        name: name.to_owned(),
        owner: owner.to_owned(),
        issue,
        fix,
    })
}

/// A hop through an ordinary trait impl, `self_ty: trait_ref`.
pub fn trait_hop(trait_ref: &str, self_ty: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Trait {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(self_ty.to_owned()),
    })
}
