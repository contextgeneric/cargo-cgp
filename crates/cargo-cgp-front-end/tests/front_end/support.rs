//! The contexts that the tests run the front end's functions on.

use cargo_cgp_front_end::{EnvReaderComponent, ProcessRunnerComponent, ReadOsEnv, RunOsProcess};
use cgp::prelude::*;

/// A front end whose effects are the operating system's, as the binary's are.
pub struct OsFrontEnd;

delegate_components! {
    OsFrontEnd {
        EnvReaderComponent: ReadOsEnv,
        ProcessRunnerComponent: RunOsProcess,
    }
}

check_components! {
    OsFrontEnd {
        EnvReaderComponent,
        ProcessRunnerComponent,
    }
}
