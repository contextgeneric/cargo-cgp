//! Structured dependency-graph nodes and their rendering.
//!
//! A dependency chain is a sequence of these nodes rather than pre-rendered strings, so the
//! [graph](super::graph) can compare nodes for identity (merging a hop or leaf several paths reach
//! in common). Each [`DepNode`] variant is one `CGP-E1xx` chain-hop class carrying the names that
//! class needs; the terminal root cause is the [`Leaf`], and a [`ChainNode`] is one or the other.
//! Each node renders to the label template of its code.

use crate::code::{
    DEP_CONSUMER_TRAIT_IMPL, DEP_DISPATCH_STEP, DEP_PROVIDER_TRAIT_IMPL, DEP_REDIRECT_LOOKUP,
    DEP_TRAIT_IMPL,
};
use crate::diagnosis::leaf::Leaf;
use crate::diagnosis::wording::{dependency_tree_leaf, quoted_list};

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
        /// The type the trait is implemented for.
        context: String,
        /// Whether that type carries wiring of its own.
        is_context: bool,
    },
    /// `CGP-E101`: a hop through a consumer-trait impl for a partial value of extensible data, a
    /// builder or an extractor, named in words since its type is generated.
    PartialConsumer {
        /// The consumer trait, with its arguments.
        trait_ref: String,
        /// The partial value the trait is implemented for.
        value: PartialValue,
    },
    /// `CGP-E102`: a hop through a provider's provider-trait impl.
    Provider {
        /// The provider trait, with its arguments after the context.
        trait_ref: String,
        /// The context the provider trait is implemented for.
        context: String,
        /// The provider.
        provider: String,
    },
    /// `CGP-E102`: a hop through a provider's provider-trait impl whose context is a partial value
    /// of extensible data, named in words since its type is generated.
    PartialProvider {
        /// The provider trait, with its arguments after the context.
        trait_ref: String,
        /// The partial value the provider trait is implemented with as its context.
        value: PartialValue,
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
        /// The type the trait is implemented for.
        self_ty: String,
    },
    /// `CGP-E105`: a hop through the step of a dispatch walk that tries one variant, whose payload
    /// the dispatched method is called with.
    Dispatch {
        /// The dispatched method.
        method: String,
        /// The variant the step tries.
        variant: String,
    },
    /// `CGP-E104`: a hop through a trait implemented for a partial value of extensible data, a
    /// builder or an extractor, named in words since its type is generated.
    PartialTrait {
        /// The trait, with its arguments.
        trait_ref: String,
        /// The partial value the trait is implemented for.
        value: PartialValue,
    },
}

/// A partial value an extensible-data operation runs on (a record builder or an enum extractor),
/// described by what it builds or matches and the state of each field or variant. Its type is one a
/// derive generates (`__PartialPerson<IsPresent, IsNothing>`), whose markers record each field's
/// state, so a chain names it in words instead: ``the builder of `Person` with `first_name` set``.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PartialValue {
    /// Whether it builds a record or matches an enum, and how it holds an enum's payloads.
    pub kind: PartialKind,
    /// The struct or enum it builds or matches, e.g. `Person`.
    pub target: String,
    /// The fields a builder holds, or the variants an extractor has ruled out, in declaration
    /// order.
    pub marked: Vec<String>,
    /// The fields a builder holds as optional (the optional builder's state), in declaration order.
    pub optional: Vec<String>,
}

/// What kind of partial value a [`PartialValue`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartialKind {
    /// A record builder, from `builder()` or `into_builder()`.
    Builder,
    /// An enum extractor that owns its payloads, from `to_extractor()`.
    Extractor,
    /// An enum extractor over shared references, from `extractor_ref()`.
    RefExtractor,
    /// An enum extractor over mutable references, from `extractor_mut()`.
    MutExtractor,
}

impl PartialKind {
    /// What a partial value of this kind is called: `builder`, `extractor`, `reference extractor`,
    /// or `mutable reference extractor`.
    pub fn noun(self) -> &'static str {
        match self {
            PartialKind::Builder => "builder",
            PartialKind::Extractor => "extractor",
            PartialKind::RefExtractor => "reference extractor",
            PartialKind::MutExtractor => "mutable reference extractor",
        }
    }

    /// The [noun](Self::noun) with its indefinite article: `a builder`, `an extractor`.
    pub fn with_article(self) -> String {
        let noun = self.noun();
        let article = if noun.starts_with('e') { "an" } else { "a" };
        format!("{article} {noun}")
    }
}

impl PartialValue {
    /// The value in words: ``the builder of `Person` with `first_name` set``, or ``the extractor of
    /// `Shape` with `Circle` ruled out``.
    pub fn describe(&self) -> String {
        let target = &self.target;
        match self.kind {
            PartialKind::Builder => {
                let mut states = Vec::new();
                if !self.marked.is_empty() {
                    states.push(format!("{} set", quoted_list(&self.marked)));
                }
                if !self.optional.is_empty() {
                    states.push(format!("{} optional", quoted_list(&self.optional)));
                }
                if states.is_empty() {
                    format!("the builder of `{target}` with no field set")
                } else {
                    format!("the builder of `{target}` with {}", states.join(" and "))
                }
            }
            PartialKind::Extractor | PartialKind::RefExtractor | PartialKind::MutExtractor => {
                let noun = self.kind.noun();
                if self.marked.is_empty() {
                    format!("the {noun} of `{target}`")
                } else {
                    format!(
                        "the {noun} of `{target}` with {} ruled out",
                        quoted_list(&self.marked)
                    )
                }
            }
        }
    }
}

impl DepNode {
    /// The rendered label: the `CGP-E1xx` code and the template of the node's class.
    pub fn render(&self) -> String {
        match self {
            DepNode::Consumer {
                trait_ref,
                context,
                is_context,
            } => {
                let subject = if *is_context { "context " } else { "" };
                format!(
                    "[{DEP_CONSUMER_TRAIT_IMPL}] consumer trait impl `{trait_ref}` for {subject}`{context}`"
                )
            }
            DepNode::Provider {
                trait_ref,
                context,
                provider,
            } => format!(
                "[{DEP_PROVIDER_TRAIT_IMPL}] provider trait impl `{trait_ref}` with context `{context}` for provider `{provider}`"
            ),
            DepNode::PartialConsumer { trait_ref, value } => format!(
                "[{DEP_CONSUMER_TRAIT_IMPL}] consumer trait impl `{trait_ref}` for {}",
                value.describe()
            ),
            DepNode::PartialProvider {
                trait_ref,
                value,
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
            DepNode::Trait { trait_ref, self_ty } => {
                format!("[{DEP_TRAIT_IMPL}] trait impl `{trait_ref}` for `{self_ty}`")
            }
            DepNode::Dispatch { method, variant } => {
                format!(
                    "[{DEP_DISPATCH_STEP}] the dispatch of `{method}` to the variant `{variant}`"
                )
            }
            DepNode::PartialTrait { trait_ref, value } => {
                format!(
                    "[{DEP_TRAIT_IMPL}] trait impl `{trait_ref}` for {}",
                    value.describe()
                )
            }
        }
    }
}

impl DepNode {
    /// Write each empty list in the hop's types as `Nil`, the payload a fieldless variant
    /// dispatches. Every hop is rendered with a standalone `Nil` as the `Product![]` the program
    /// writes, while the hops below a dispatch step to a fieldless variant hold its payload, which
    /// the leaf and the `@Component.Nil` entry name `Nil`.
    ///
    /// Precondition: the hop is below a dispatch step to a fieldless variant, where each
    /// [`EMPTY_PRODUCT`] stands for that variant's `Nil` payload (assumed: such a hop's types hold
    /// no other empty list); elsewhere a `Product![]` the program wrote would be rewritten.
    pub fn write_empty_lists_as_nil(&mut self) {
        fn nil(text: &mut String) {
            *text = text.replace(EMPTY_PRODUCT, "Nil");
        }
        match self {
            DepNode::Consumer {
                trait_ref, context, ..
            }
            | DepNode::Provider {
                trait_ref, context, ..
            }
            | DepNode::ProviderRequired {
                trait_ref, context, ..
            } => {
                nil(trait_ref);
                nil(context);
            }
            DepNode::PartialConsumer { trait_ref, .. }
            | DepNode::PartialProvider { trait_ref, .. }
            | DepNode::PartialTrait { trait_ref, .. } => nil(trait_ref),
            DepNode::Redirect { key, .. } => nil(key),
            DepNode::Trait { trait_ref, self_ty } => {
                nil(trait_ref);
                nil(self_ty);
            }
            DepNode::Dispatch { .. } => {}
        }
    }
}

/// How the driver renders a standalone empty list, the `Product![]` a program writes for `Nil`.
pub const EMPTY_PRODUCT: &str = "Product![]";

/// A node of the rendered dependency graph: an interior [`DepNode`] hop or the terminal root-cause
/// [`Leaf`]. Node identity (used by the graph to merge shared nodes) is structural equality on this
/// enum.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChainNode {
    /// An interior hop of the chain.
    Hop(DepNode),
    /// The root cause the chain ends at.
    Leaf(Leaf),
}

impl ChainNode {
    /// The rendered label of this node: the hop template, or the terminal leaf's tree form.
    pub fn render(&self) -> String {
        match self {
            ChainNode::Hop(hop) => hop.render(),
            ChainNode::Leaf(leaf) => dependency_tree_leaf(leaf),
        }
    }
}
