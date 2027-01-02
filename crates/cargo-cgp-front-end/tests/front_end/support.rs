//! The contexts that the tests run the front end's functions on.

use cargo_cgp_front_end::{
    EnvReaderComponent, ErrorReporterComponent, ExpansionStoreComponent, FetchCratesIoIndex,
    FileFinderComponent, FindOsFile, IndexFetcherComponent, LocateCurrentExe, PrintToOsStreams,
    ProcessRunnerComponent, ReadOsEnv, ReportAnyhowChain, RunOsProcess, SelfLocatorComponent,
    StoreExpansionInTemp, UserTellerComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

/// A front end whose effects are the operating system's and whose errors are `anyhow`'s, as the
/// binary's are.
pub struct OsFrontEnd;

delegate_components! {
    OsFrontEnd {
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

check_components! {
    OsFrontEnd {
        EnvReaderComponent,
        ErrorReporterComponent,
        ExpansionStoreComponent,
        FileFinderComponent,
        IndexFetcherComponent,
        ProcessRunnerComponent,
        SelfLocatorComponent,
        UserTellerComponent,
    }
}
