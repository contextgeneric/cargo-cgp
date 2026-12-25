//! A root cause of the tests' own, with the hops that lead to it. The graph needs no more of a leaf
//! than its context wires.

use cargo_cgp_cause::{
    CauseDescriber, CauseDescriberComponent, DepNode, LeafTypeProviderComponent, Subject,
};
use cgp::prelude::*;

/// A root cause.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Leaf {
    /// An unmet bound, named by its summary.
    Bound(String),
    /// A type that differs from the required one. The component is not in its sentence, so two of
    /// them read alike and stay apart.
    Mismatch {
        /// The component whose wiring gives the type.
        component: String,
    },
}

/// Words a [`Leaf`].
#[cgp_impl(new DescribeLeaf)]
impl CauseDescriber<Leaf> {
    fn describe_cause(&self, cause: &Leaf) -> String {
        match cause {
            Leaf::Bound(summary) => format!("the trait bound `{summary}` is not satisfied"),
            Leaf::Mismatch { .. } => "abstract type `Error` of `HasErrorType` on `App` is \
                                      `String`, but `AppError` is required"
                .to_owned(),
        }
    }

    fn cause_code(&self, cause: &Leaf) -> &'static str {
        match cause {
            Leaf::Bound(_) => "CGP-E117",
            Leaf::Mismatch { .. } => "CGP-E116",
        }
    }
}

/// A context over [`Leaf`].
pub struct LeafCx;

delegate_components! {
    LeafCx {
        LeafTypeProviderComponent: UseType<Leaf>,
        CauseDescriberComponent: DescribeLeaf,
    }
}

/// A node of a chain that ends at a [`Leaf`].
pub type ChainNode = cargo_cgp_cause::ChainNode<LeafCx>;

/// A hop through an ordinary trait impl, `self_ty: trait_ref`.
pub fn trait_hop(trait_ref: &str, self_ty: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Trait {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(self_ty.to_owned()),
    })
}

/// A hop through a namespace redirect along `path`, looked up in `table` for `key`.
pub fn redirect(path: &str, table: &str, key: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Redirect {
        path: path.to_owned(),
        table: table.to_owned(),
        key: key.to_owned(),
    })
}
