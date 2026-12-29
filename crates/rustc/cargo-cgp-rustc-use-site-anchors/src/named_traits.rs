//! The traits that the failing code names.

use cargo_cgp_rustc_anchors::AnchorInput;
use cargo_cgp_rustc_method_calls::method_calls_at;
use rustc_middle::ty::{AssocKind, TyCtxt};
use rustc_span::def_id::DefId;
use rustc_span::{Span, Symbol};

/// What a diagnostic says about the traits that the failing code needs.
///
/// That a context does not have a trait proves little about an error, since wiring is lazy: a
/// correct program can wire a component that fails and that nothing uses. Something at the failure
/// has to name the trait too.
pub struct NamedTraits<'d> {
    /// The names of the methods called at the diagnostic's carets.
    methods: Vec<Symbol>,
    /// Every place of the diagnostic.
    places: &'d [Span],
}

impl<'d> NamedTraits<'d> {
    /// What `input` names.
    pub fn read(tcx: TyCtxt<'_>, input: &'d AnchorInput<'_>) -> Self {
        let calls = method_calls_at(tcx, input.primary_spans);
        Self {
            methods: calls.iter().map(|call| call.method).collect(),
            places: &input.spans,
        }
    }

    /// Whether a method called at a caret has the name of a method of `trait_did` with a receiver.
    pub fn is_called(&self, tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
        self.methods.iter().any(|&name| {
            tcx.associated_items(trait_did)
                .filter_by_name_unhygienic(name)
                .any(|item| matches!(item.kind, AssocKind::Fn { has_self: true, .. }))
        })
    }

    /// Whether a place of the diagnostic is on the definition of `trait_did`.
    pub fn is_noted(&self, tcx: TyCtxt<'_>, trait_did: DefId) -> bool {
        let definition = tcx.def_span(trait_did);
        self.places.iter().any(|&place| definition.contains(place))
    }
}
