//! The traits that the failing code names.

use cargo_cgp_rustc_anchors::AnchorInput;
use cargo_cgp_rustc_method_calls::{MethodCall, method_calls_at};
use cargo_cgp_rustc_method_traits::traits_meant;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// What a diagnostic says about the traits that the failing code needs.
///
/// That a context does not have a trait proves little about an error, since wiring is lazy: a
/// correct program can wire a component that fails and that nothing uses. Something at the failure
/// has to name the trait too.
pub struct NamedTraits<'tcx, 'd> {
    /// The method calls at the diagnostic's carets.
    calls: Vec<MethodCall<'tcx>>,
    /// Every place of the diagnostic.
    places: &'d [Span],
}

impl<'tcx, 'd> NamedTraits<'tcx, 'd> {
    /// What `input` names.
    pub fn read(tcx: TyCtxt<'tcx>, input: &'d AnchorInput<'_>) -> Self {
        Self {
            calls: method_calls_at(tcx, input.primary_spans),
            places: &input.spans,
        }
    }

    /// The consumer and blanket traits that the calls at the carets mean, if their receiver is
    /// `context`.
    pub fn called_on(&self, tcx: TyCtxt<'tcx>, context: Ty<'tcx>) -> Vec<DefId> {
        let meant = |call| traits_meant(tcx, call, context);
        let traits = self.calls.iter().flat_map(meant);
        traits.map(|(trait_did, _, _)| trait_did).collect()
    }

    /// Whether a place of the diagnostic is on the definition of `trait_did`.
    pub fn is_noted(&self, tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
        let definition = tcx.def_span(trait_did);
        self.places.iter().any(|&place| definition.contains(place))
    }
}
