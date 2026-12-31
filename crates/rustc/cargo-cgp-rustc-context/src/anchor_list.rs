//! What the compiler's context makes of a failure: its anchors, as one type-level list in the order
//! in which they are tried, the walk that explains an overflow, and the check of rustc's advice on
//! a method call.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md`.

use cargo_cgp_rustc_anchors::{FailureResolverComponent, GatedAnchors};
use cargo_cgp_rustc_call_anchors::{BoundCall, CallSite, DataCall, DispatchCall, ProviderCall};
use cargo_cgp_rustc_check_anchors::{CheckEntry, ForwardingEntry, ProviderCheck};
use cargo_cgp_rustc_impl_anchors::{ImplSite, WrapperChain};
use cargo_cgp_rustc_method_calls::{CountArguments, LeftOutContextFinderComponent};
use cargo_cgp_rustc_overflow::{OverflowExplainerComponent, WalkFromCaret};
use cargo_cgp_rustc_use_site_anchors::{UseSite, UseSiteBlanketTrait, UseSiteConsumer};
use cgp::prelude::*;

use crate::RustcCx;

/// The anchors, in the order they are tried.
pub type Anchors = Product![
    // A check entry: the obligation recovered from the check impl at the caret.
    CheckEntry,
    // A `#[check_providers]` entry, anchored the same way on the provider it lists.
    ProviderCheck,
    // A hand-written `impl … for Context` block the failure surfaces inside, which recovers the
    // exact failing obligation with its concrete component parameters, more precisely than a
    // use-site re-check.
    ImplSite,
    // A wrapper implemented on a foreign type holding the context
    // (`impl … for Router<Arc<MockApp>>`), whose CGP consumer failure sits several `where`-clause
    // hops down.
    WrapperChain,
    // The failing call expression itself: a consumer-method call whose receiver types, a
    // consumer-method `E0277` whose spans never touch the context's definition (a `Code`-dispatched
    // handler pipeline that matches unconditionally), and a direct call to a `#[cgp_fn]` trait
    // method. A call names the obligation its expression needs. This anchor therefore runs before
    // the use-site anchors, which take the context from the spans and guess the obligation.
    CallSite,
    // A use-site failure whose call the call-site anchor cannot type, such as a call on a field
    // access: the context comes from the diagnostic's spans, and the component from the called
    // method or from a span on one of its traits.
    UseSite,
    // A namespace-joined context's wiring lives in the namespace, not its own `DelegateComponent`
    // impls, so the re-check above finds nothing; the consumer trait the diagnostic names leads
    // through the namespace.
    UseSiteConsumer,
    // A "no method named" call: through a `#[cgp_auto_dispatch]` trait, whose blanket impl fails
    // on the enum's own bounds, such as a missing data derive, before rustc lists any, or through
    // a consumer or blanket trait that is in scope at the call.
    DispatchCall,
    // A call to one of CGP's extensible-data operations, whose value is often another data
    // operation's result (a builder chain, a remainder bound by a pattern) or named by a
    // type-relative path (`Shape::from_variant(…)`). A data-call-only shape reaches this entry, and
    // a method that the probe did not find the one before it too.
    DataCall,
    // A provider trait's method called through the provider's own path
    // (`PipeHandlers::<…>::compute(&(), …)`), which asserts the provider trait directly.
    ProviderCall,
    // A bound of a generic function or of a tuple struct that the call instantiates
    // (`fail::<App>()`, `Holder(app)`), read off the `where` clauses of its declaration: an `E0277`
    // whose trait no span names and whose context no receiver carries, or an `E0271` on an
    // associated type the bound's impl constrains.
    BoundCall,
    // A `#[cgp_fn]` / `#[blanket_trait]` blanket trait the diagnostic names in its spans, required
    // through a `where` bound or supertrait, or by a direct call that the call-site anchor cannot
    // type.
    UseSiteBlanketTrait,
    // A `Key -> Table` wiring entry whose table lacks the key: the compiler reports the entry's own
    // forwarding bound, and the consumer the entry wires names the cause.
    ForwardingEntry,
];

delegate_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        FailureResolverComponent: GatedAnchors<Anchors>,
        OverflowExplainerComponent: WalkFromCaret,
        LeftOutContextFinderComponent: CountArguments,
    }
}

check_components! {
    <'a, 'tcx> RustcCx<'a, 'tcx> {
        FailureResolverComponent,
        OverflowExplainerComponent,
        LeftOutContextFinderComponent,
    }
}
