//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    ComponentKeyReaderComponent, ItemNamerComponent, MisusedDependencyRecognizerComponent,
    SourceTextReaderComponent,
};
use cargo_cgp_rustc_components::ReadProviderBlanket;
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadSourceMap, RustcFactTypes};
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::with_expanded_tcx;
use cargo_cgp_rustc_trait_misuse::{
    CountOwnTypeParams, ReadContextImpls, ReadImplsForType, ReadMisusedDependency,
    SearchMarkerImpls,
};
use cargo_cgp_trait_misuse::{
    ContextImplListerComponent, MissingMarkerRecognizerComponent, TypeImplListerComponent,
    TypeParamCounterComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
        ComponentKeyReaderComponent: ReadProviderBlanket,
        ContextImplListerComponent: ReadContextImpls,
        ItemNamerComponent: NameItemByDefId,
        MissingMarkerRecognizerComponent: SearchMarkerImpls,
        MisusedDependencyRecognizerComponent: ReadMisusedDependency,
        SourceTextReaderComponent: ReadSourceMap,
        TypeImplListerComponent: ReadImplsForType,
        TypeParamCounterComponent: CountOwnTypeParams,
    }
}

/// A module with a component, a provider of it, and a component with parameters.
const SHOP: &str = "pub mod shop {
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct GreetHello;
    #[cgp_impl(GreetHello)]
    impl Greeter { fn greet(&self) {} }
    #[cgp_component { name: ReaderComponent<'a, T>, provider: Reader }]
    pub trait CanRead<'a, T> { fn read(&self, from: &'a T); }
}
";

/// Resolve the names of `items`, after [`SHOP`], and run `check` with the compiler's context and
/// the whole source.
pub fn with_names(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("{SHOP}{items}\n");
    with_expanded_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
