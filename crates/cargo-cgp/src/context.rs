//! The context that the front end's functions run on, and the providers it chooses for them.

use std::env::JoinPathsError;
use std::io;
use std::string::FromUtf8Error;

use cargo_cgp_front_end::{
    EnvReaderComponent, ErrorReporterComponent, ExpansionStoreComponent, FetchCratesIoIndex,
    FileFinderComponent, FindOsFile, IndexFetcherComponent, LocateCurrentExe, PrintToOsStreams,
    ProcessRunnerComponent, ReadOsEnv, ReportAnyhowChain, RunOsProcess, SelfLocatorComponent,
    StoreExpansionInTemp, UserTellerComponent,
};
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

/// The context of the `cargo-cgp` binary, whose errors are `anyhow`'s, and which asks the operating
/// system for every effect.
pub struct CargoCgp;

delegate_components! {
    CargoCgp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        EnvReaderComponent: ReadOsEnv,
        ErrorReporterComponent: ReportAnyhowChain,
        ExpansionStoreComponent: StoreExpansionInTemp,
        FileFinderComponent: FindOsFile,
        IndexFetcherComponent: FetchCratesIoIndex,
        ProcessRunnerComponent: RunOsProcess,
        SelfLocatorComponent: LocateCurrentExe,
        UserTellerComponent: PrintToOsStreams,
    }
}

// Two more errors are raised through this table. The check of `IndexFetcherComponent` covers
// `ureq`'s, and the binary's call of `run` covers `semver`'s, so this crate depends on neither.
check_components! {
    <'a> CargoCgp {
        EnvReaderComponent,
        ErrorReporterComponent,
        ErrorTypeProviderComponent,
        ExpansionStoreComponent,
        FileFinderComponent,
        IndexFetcherComponent,
        ProcessRunnerComponent,
        SelfLocatorComponent,
        UserTellerComponent,
        [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: [
            io::Error,
            FromUtf8Error,
            JoinPathsError,
            FormattedArguments<'a>,
        ],
        [ErrorWrapperComponent, ErrorWrapperWithContextComponent]: FormattedArguments<'a>,
    }
}
