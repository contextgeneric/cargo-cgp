//! Structured dependency-graph nodes and their rendering.
//!
//! A dependency chain is a sequence of these nodes rather than pre-rendered strings, so the
//! [graph](super::graph) can compare nodes for identity (merging a hop or leaf several paths reach
//! in common). Each [`DepNode`] variant is one `CGP-E1xx` chain-hop class carrying the names that
//! class needs; the terminal root cause is the context's leaf, and a [`ChainNode`] is one or the
//! other. Each node renders to the label template of its code.

use cargo_cgp_item_names::NIL_TYPE;
use cargo_cgp_partial::PartialValue;
use cgp::prelude::*;

use crate::code::{
    DEP_CONSUMER_TRAIT_IMPL, DEP_DISPATCH_STEP, DEP_PROVIDER_TRAIT_IMPL, DEP_REDIRECT_LOOKUP,
    DEP_TRAIT_IMPL,
};
use crate::diagnosis::cause::{DependencyTreeLeaf, HasLeafType};

/// One interior hop of a dependency chain (a wiring step the walk descended), tagged by the
/// `CGP-E1xx` rendering template it takes. The trait-bearing variants keep the trait reference
/// *with* its generic arguments (`CanCalculateArea<f64>`), rendered in full: every CGP construct a
/// chain names is shown as written, since the type a reader is tracing is the point of the chain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DepNode {
    /// `CGP-E101`: a hop through a consumer-trait impl. `is_context` says whether the type the
    /// trait is implemented for carries wiring of its own, which makes it a context; any other
    /// type, such as a type argument the consumer is required of, is named plainly.
    Consumer {
        /// The consumer trait, with its arguments.
        trait_ref: String,
        /// What the trait is implemented for.
        subject: Subject,
        /// Whether the subject is a type that carries wiring of its own; `false` for a partial
        /// value, which is named in words alone.
        is_context: bool,
    },
    /// `CGP-E102`: a hop through a provider's provider-trait impl.
    Provider {
        /// The provider trait, with its arguments after the context.
        trait_ref: String,
        /// The context the provider trait is implemented for.
        subject: Subject,
        /// The provider.
        provider: String,
    },
    /// `CGP-E102`: a requirement of a provider trait on a provider that has no impl of it: the
    /// step reads as what is required, not as an impl the program has, and the leaf beneath it
    /// states that the provider is not one.
    ProviderRequired {
        /// The provider trait required, with its arguments after the context.
        trait_ref: String,
        /// The context it is required for.
        context: String,
        /// The type it is required of, which has no impl of it.
        provider: String,
    },
    /// `CGP-E103`: a hop through a namespace/`open` `RedirectLookup<Table, Path>`, labeled with
    /// the `Table` the path is looked up in: the context for its own redirects, or an aggregate
    /// provider for one that opens its own components. `key` is the dispatched value (`<Outer>`);
    /// it is part of the node's *identity*, so two lookups along the same route for different keys
    /// stay distinct nodes rather than merging in the graph, but not its rendered label, since
    /// that dispatched value already shows on the child provider node.
    Redirect {
        /// The path looked up, as `@`-path notation.
        path: String,
        /// The table the path is looked up in.
        table: String,
        /// The dispatched value, part of the node's identity but not its label.
        key: String,
    },
    /// `CGP-E104`: a hop through any other trait (a user's blanket trait, a wrapper, or an ordinary
    /// bound restated as an impl).
    Trait {
        /// The trait, with its arguments.
        trait_ref: String,
        /// What the trait is implemented for.
        subject: Subject,
    },
    /// `CGP-E105`: a hop through the step of a dispatch walk that tries one variant, whose payload
    /// the dispatched method is called with.
    Dispatch {
        /// The dispatched method.
        method: String,
        /// The variant the step tries.
        variant: String,
    },
}

/// What a hop's trait is implemented for, or the context of a provider hop.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Subject {
    /// A type, rendered in full.
    Type(String),
    /// A partial value of extensible data, a builder or an extractor, named in words since its type
    /// is generated.
    Partial(PartialValue),
}

impl Subject {
    /// The subject as a label names it: a type in backticks, or a partial value in words.
    pub fn describe(&self) -> String {
        match self {
            Subject::Type(name) => format!("`{name}`"),
            Subject::Partial(value) => value.describe(),
        }
    }
}

impl DepNode {
    /// The rendered label: the `CGP-E1xx` code and the template of the node's class.
    pub fn render(&self) -> String {
        match self {
            DepNode::Consumer {
                trait_ref,
                subject,
                is_context,
            } => {
                let noun = if *is_context { "context " } else { "" };
                format!(
                    "[{DEP_CONSUMER_TRAIT_IMPL}] consumer trait impl `{trait_ref}` for {noun}{}",
                    subject.describe()
                )
            }
            DepNode::Provider {
                trait_ref,
                subject: Subject::Type(context),
                provider,
            } => format!(
                "[{DEP_PROVIDER_TRAIT_IMPL}] provider trait impl `{trait_ref}` with context `{context}` for provider `{provider}`"
            ),
            DepNode::Provider {
                trait_ref,
                subject: Subject::Partial(value),
                provider,
            } => format!(
                "[{DEP_PROVIDER_TRAIT_IMPL}] provider trait impl `{trait_ref}` for provider `{provider}` on {}",
                value.describe()
            ),
            DepNode::ProviderRequired {
                trait_ref,
                context,
                provider,
            } => format!(
                "[{DEP_PROVIDER_TRAIT_IMPL}] provider trait `{trait_ref}` required of provider `{provider}` with context `{context}`"
            ),
            DepNode::Redirect { path, table, .. } => {
                format!("[{DEP_REDIRECT_LOOKUP}] redirect lookup to `{path}` in `{table}`")
            }
            DepNode::Trait { trait_ref, subject } => format!(
                "[{DEP_TRAIT_IMPL}] trait impl `{trait_ref}` for {}",
                subject.describe()
            ),
            DepNode::Dispatch { method, variant } => {
                format!(
                    "[{DEP_DISPATCH_STEP}] the dispatch of `{method}` to the variant `{variant}`"
                )
            }
        }
    }
}

impl DepNode {
    /// Write each empty list in the hop's trait, in its subject, and in a redirect's key as `Nil`,
    /// the payload a fieldless variant dispatches. Every hop renders a standalone `Nil` as the
    /// `Product![]` a program writes. The hops below a dispatch step to a fieldless variant hold
    /// that variant's payload, which the leaf and the `@Component.Nil` entry name `Nil`. A provider
    /// and a partial value are left as they are.
    ///
    /// Precondition: the hop is below a dispatch step to a fieldless variant, where each
    /// [`EMPTY_PRODUCT`] stands for that variant's `Nil` payload (assumed: such a hop's types hold
    /// no other empty list); elsewhere a `Product![]` the program wrote would be rewritten.
    pub fn write_empty_lists_as_nil(&mut self) {
        fn nil(text: &mut String) {
            *text = text.replace(EMPTY_PRODUCT, NIL_TYPE);
        }
        match self {
            DepNode::Consumer {
                trait_ref, subject, ..
            }
            | DepNode::Provider {
                trait_ref, subject, ..
            }
            | DepNode::Trait { trait_ref, subject } => {
                nil(trait_ref);
                if let Subject::Type(name) = subject {
                    nil(name);
                }
            }
            DepNode::ProviderRequired {
                trait_ref, context, ..
            } => {
                nil(trait_ref);
                nil(context);
            }
            DepNode::Redirect { key, .. } => nil(key),
            DepNode::Dispatch { .. } => {}
        }
    }
}

/// How the driver renders a standalone empty list, the `Product![]` a program writes for `Nil`.
pub const EMPTY_PRODUCT: &str = "Product![]";

/// The nodes of a chain, in a module without functions, so that a reader of them needs a leaf type
/// and nothing else.
#[cgp_module(HasChainTypes)]
#[use_type(HasLeafType.Leaf)]
pub mod chain_types {
    use super::{DepNode, HasLeafType};

    /// A node of the rendered dependency graph: an interior [`DepNode`] hop or the terminal root
    /// cause. Node identity (used by the graph to merge shared nodes) is structural equality on
    /// this enum.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum ChainNode {
        /// An interior hop of the chain.
        Hop(DepNode),
        /// The root cause the chain ends at. The merge of causes clears it of the facts for a
        /// `help`, so nodes of one cause are equal.
        Leaf(Leaf),
    }
}

/// The rendered label of `node`: the hop template, or the terminal leaf's tree form.
#[cgp_fn]
#[uses(DependencyTreeLeaf)]
#[use_type(HasChainTypes.{open ChainNode})]
pub fn render_node(&self, node: &ChainNode) -> String {
    match node {
        ChainNode::Hop(hop) => hop.render(),
        ChainNode::Leaf(leaf) => self.dependency_tree_leaf(leaf),
    }
}
