//! The contexts that the tests run the front end's functions on.

use cargo_cgp_front_end::{
    EnvReaderComponent, ExpansionStoreComponent, FetchCratesIoIndex, FileFinderComponent,
    FindOsFile, IndexFetcherComponent, LocateCurrentExe, PrintToOsStreams, ProcessRunnerComponent,
    ReadOsEnv, RunOsProcess, SelfLocatorComponent, StoreExpansionInTemp, UserTellerComponent,
};
use cgp::prelude::*;

/// A front end whose effects are the operating system's, as the binary's are.
pub struct OsFrontEnd;

delegate_components! {
    OsFrontEnd {
        EnvReaderComponent: ReadOsEnv,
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
        ExpansionStoreComponent,
        FileFinderComponent,
        IndexFetcherComponent,
        ProcessRunnerComponent,
        SelfLocatorComponent,
        UserTellerComponent,
    }
}
