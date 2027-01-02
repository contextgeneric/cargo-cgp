//! The traits that the failing code names.

use cargo_cgp_rustc_anchors::AnchorInput;
use cargo_cgp_rustc_components::consumer_provider_trait;
use cargo_cgp_rustc_handle::trait_name;
use cargo_cgp_rustc_method_calls::{MethodCall, method_calls_at};
use cargo_cgp_rustc_method_traits::{traits_meant, traits_with_method};
use cargo_cgp_signals::quoted_bounds;
use cargo_cgp_syntax::{split_generics, split_top_level};
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// What a diagnostic says about the traits that the failing code needs.
///
/// That a context does not have a trait proves little about an error, since wiring is lazy: a
/// correct program can wire a component that fails and that nothing uses. Something at the failure
/// has to name the trait too.
pub struct NamedTraits<'tcx, 'd> {
    /// The method calls at the diagnostic's carets that the failure can be about. A call is left
    /// out where the diagnostic notes a bound of the method itself, as `Other: CanGreet` of
    /// `fn visit<Other: CanGreet>(&self, guest: &Other)`. The argument then fails the bound, and
    /// does not need the trait of the method.
    calls: Vec<MethodCall<'tcx>>,
    /// The places of the diagnostic, without those that rustc marks for such a bound: the bound
    /// itself, its method, and the trait around them.
    pub places: Vec<Span>,
    /// The bounds that the diagnostic's texts quote, each as its type and its trait.
    bounds: Vec<(&'d str, &'d str)>,
}

impl<'tcx, 'd> NamedTraits<'tcx, 'd> {
    /// What `input` names.
    pub fn read(tcx: TyCtxt<'tcx>, input: &AnchorInput<'d>) -> Self {
        let mut calls = method_calls_at(tcx, input.primary_spans);
        let mut places = input.spans.clone();
        calls.retain(|call| {
            let mut is_kept = true;
            for (trait_did, method_did, _) in traits_with_method(tcx, call.method) {
                let own_bounds = tcx.clauses_of(method_did).clauses;
                let is_own = |place: &Span| own_bounds.iter().any(|(_, bound)| bound == place);
                if input.spans.iter().any(is_own) {
                    // The definition of the provider trait covers the whole body.
                    let around = tcx.def_span(trait_did).to(tcx.def_span(method_did));
                    places.retain(|place| !is_own(place) && !around.contains(*place));
                    is_kept = false;
                }
            }
            is_kept
        });
        let bounds = input.texts.iter().flat_map(|text| quoted_bounds(text));
        Self {
            calls,
            places,
            bounds: bounds.collect(),
        }
    }

    /// The consumer and blanket traits that the calls at the carets mean, if their receiver is
    /// `context`.
    pub fn called_on(&self, tcx: TyCtxt<'tcx>, context: Ty<'tcx>) -> Vec<DefId> {
        let meant = |call| traits_meant(tcx, call, context);
        let traits = self.calls.iter().flat_map(meant);
        traits.map(|(trait_did, _, _)| trait_did).collect()
    }

    /// Whether the diagnostic says that `context` has to implement `trait_did`, as the note
    /// ``required for `App` to implement `CanGreet` `` does. For a consumer trait, a bound
    /// `App: Greeter<App>` on its provider trait says it too. rustc can write the type of the first
    /// one as an associated type, which the second one resolves.
    ///
    /// The places alone do not tell. Almost every type lacks the trait. rustc also marks the
    /// definition of a type that fails another bound further down, and the caret can hold a value
    /// that only leads to the context, as `server` in `greet_all(&server.app)`.
    pub fn is_required_of(&self, tcx: TyCtxt<'_>, trait_did: DefId, context: Ty<'_>) -> bool {
        let Some(context) = context.ty_adt_def() else {
            return false;
        };
        let context = tcx.def_path_str(context.did());
        let consumer = trait_name(tcx, trait_did);
        let provider = consumer_provider_trait(tcx, trait_did).map(|did| trait_name(tcx, did));
        self.bounds.iter().any(|&(ty, trait_ref)| {
            let (path, args) = split_generics(trait_ref).unwrap_or((trait_ref, ""));
            let is_on_itself = || split_top_level(args).first() == Some(&ty);
            ty.split('<').next() == Some(context.as_str())
                && (path == consumer || Some(path) == provider.as_deref() && is_on_itself())
        })
    }

    /// Whether one of the places is on the definition of `trait_did`.
    pub fn is_noted(&self, tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
        let definition = tcx.def_span(trait_did);
        self.places.iter().any(|&place| definition.contains(place))
    }
}
