//! The recovered root cause(s) of a check failure, in owned rustc-free form.
//!
//! The typed resolver builds these from live compiler state, and other crates word them.
//! Keeping the model rustc-free lets the whole diagnosis-to-text layer be unit-tested without a
//! `TyCtxt`.

use cargo_cgp_cause::Causes;
use cargo_cgp_partial::PartialValue;
use cgp::prelude::*;

use crate::RealLeaf;

/// A provider that fails to implement a provider trait: a `#[check_providers]` entry, or a
/// provider's own method called directly (`CGP-E002`). [`Resolved::consumers`] names the provider
/// trait, which the provider lacks for [`Resolved::context`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderFailure {
    /// The provider, as the program writes its type.
    pub provider: String,
}

/// A call to one of CGP's extensible-data traits, a cast such as `CanUpcast`, a builder operation
/// such as `BuildField`, or an extractor operation (`CGP-E050`). It is worded with the plain trait
/// sentence, since these traits are not components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataOperationFailure;

/// A call to a builder step, initializer, or composite from `#[builder]` or `#[cgp_builder]`,
/// recognized by its marker supertrait (`CGP-E051`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuilderStepFailure {
    /// The partial value that the step runs on, for the class sentence to name in words. An
    /// initializer runs on the context type itself, so it holds `None`.
    pub value: Option<PartialValue>,
}

/// A CGP consumer trait that is not implemented for its subject (`CGP-E001`), from a
/// `check_components!` entry, a consumer-method call, or an `impl` block of the trait itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerFailure;

/// Any other trait that fails: a hand-written wrapper such as `CanHandleApiSend`, or a `#[cgp_fn]`
/// blanket trait (`CGP-E003`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapperFailure;

/// What the failing trait is, chosen by the anchor that matched the caret. It selects a block's
/// class code and how its class sentence names the trait.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum ResolvedClass {
    /// A provider trait that a provider lacks.
    Provider(ProviderFailure),
    /// An operation of extensible data.
    DataOperation(DataOperationFailure),
    /// A builder step.
    BuilderStep(BuilderStepFailure),
    /// A consumer trait.
    Consumer(ConsumerFailure),
    /// Any other trait.
    Wrapper(WrapperFailure),
}

/// The recovered root cause(s) of a check failure, in owned form so they outlive the inference
/// contexts they were read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The type the failing trait(s) are (not) implemented for: the header subject. Usually the
    /// checked context itself (`Rectangle`), but for a wrapper implemented on a *foreign* type that
    /// merely holds the context (`Router<Arc<MockApp>>`), it is that foreign type, and
    /// [`subject_is_context`](Resolved::subject_is_context) is then `false`.
    pub context: String,
    /// The trait(s) the context fails to implement, with a generic component's extra parameters
    /// reattached (e.g. `CanCalculateArea<f64>`), one per failing component, in first-seen order.
    /// The emitter words a rewritten main message around these.
    pub consumers: Vec<String>,
    /// What the failing trait is, which selects the block's class.
    pub class: ResolvedClass,
    /// Whether [`context`](Resolved::context) is the checked CGP context itself (`true`, the usual
    /// case) or a foreign wrapper type the failing trait is implemented for that merely holds the
    /// context (`false`), as `Router<Arc<MockApp>>` does for a routing trait. It selects whether
    /// the header calls the subject a `context` or names it plainly, so a foreign wrapper is not
    /// mislabelled a context.
    pub subject_is_context: bool,
    /// The root causes, one entry per distinct leaf, in first-seen order.
    pub causes: Causes<RealLeaf>,
    /// The first larger requirement of a lookup that grows at every step below the failing trait
    /// (`CanShow<Vec<u8>>`), when the walk to the causes stopped in one. The causes stand beside
    /// that lookup, so a block that lists them has to say that it grows too.
    pub growing: Option<String>,
}
