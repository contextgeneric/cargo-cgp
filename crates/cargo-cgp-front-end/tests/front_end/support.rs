//! The contexts that the tests run the front end's functions on.

use cargo_cgp_front_end::{
    EnvReaderComponent, LocateCurrentExe, ProcessRunnerComponent, ReadOsEnv, RunOsProcess,
    SelfLocatorComponent,
};
use cgp::prelude::*;

/// A front end whose effects are the operating system's, as the binary's are.
pub struct OsFrontEnd;

delegate_components! {
    OsFrontEnd {
        EnvReaderComponent: ReadOsEnv,
        ProcessRunnerComponent: RunOsProcess,
        SelfLocatorComponent: LocateCurrentExe,
    }
}

check_components! {
    OsFrontEnd {
        EnvReaderComponent,
        ProcessRunnerComponent,
        SelfLocatorComponent,
    }
}
