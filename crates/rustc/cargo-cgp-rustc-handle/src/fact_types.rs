//! The compiler's types, for a context to wire, and for a reader that has the handle alone.

use std::marker::PhantomData;

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, ObligationTypeProviderComponent, SpanTypeProviderComponent,
    TraitRefTypeProviderComponent, TyTypeProviderComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// The types that the result of a fact holds, such as those of a
/// [`WiringEntry`](cargo_cgp_facts::WiringEntry). A result over them is the one that the compiler's
/// context gives, since that context takes its types from here, at the path
/// `@cargo_cgp.facts.types`.
pub struct RustcFactTypes<'tcx>(PhantomData<TyCtxt<'tcx>>);

delegate_components! {
    <'tcx> RustcFactTypes<'tcx> {
        DefIdTypeProviderComponent: UseType<DefId>,
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        SpanTypeProviderComponent: UseType<Span>,
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        ObligationTypeProviderComponent: UseType<ty::PolyTraitClause<'tcx>>,
    }
}
