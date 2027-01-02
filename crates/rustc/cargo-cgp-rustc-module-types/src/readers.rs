//! The readers of this crate as one provider.

use cargo_cgp_module_types::{
    AliasUseFinderComponent, DefinitionContextReaderComponent, ModuleAliasReaderComponent,
    ModuleTypeListerComponent,
};
use cgp::prelude::*;

use crate::{ReadAliasOfModule, ReadAliasPaths, ReadImplHeader, ScanModuleTraits};

/// Answers the questions that `cargo-cgp-module-types` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.module_types`.
pub struct ModuleTypeReaders;

delegate_components! {
    ModuleTypeReaders {
        ModuleTypeListerComponent: ScanModuleTraits,
        ModuleAliasReaderComponent: ReadAliasOfModule,
        AliasUseFinderComponent: ReadAliasPaths,
        DefinitionContextReaderComponent: ReadImplHeader,
    }
}
