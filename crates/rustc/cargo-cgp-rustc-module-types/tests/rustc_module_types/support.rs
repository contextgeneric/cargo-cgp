//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_module_types::{
    AliasUseFinderComponent, DefinitionContextReaderComponent, ModuleAliasReaderComponent,
    ModuleTypeListerComponent,
};
use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_module_types::{
    ReadAliasOfModule, ReadAliasPaths, ReadImplHeader, ScanModuleTraits,
};
use cargo_cgp_rustc_testing::with_tcx;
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
        ModuleTypeListerComponent: ScanModuleTraits,
        ModuleAliasReaderComponent: ReadAliasOfModule,
        AliasUseFinderComponent: ReadAliasPaths,
        DefinitionContextReaderComponent: ReadImplHeader,
    }
}

/// Compile `items` beside an abstract type `Unit` of `HasUnitType`, and run `check` with the
/// compiler's context.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>) + Send) {
    let source = format!(
        "use cgp::prelude::*;\n#[cgp_type]\npub trait HasUnitType {{ type Unit; }}\n{items}\n"
    );
    with_tcx(&source, |tcx| check(ReaderCx { tcx }));
}
