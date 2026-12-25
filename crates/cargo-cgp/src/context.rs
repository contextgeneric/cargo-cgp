//! The context that the front end's functions run on, and the providers it chooses for them.

use std::env::JoinPathsError;
use std::io;
use std::string::FromUtf8Error;

use cargo_cgp_front_end::{EnvReaderComponent, ProcessRunnerComponent, ReadOsEnv, RunOsProcess};
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

/// The context of the `cargo-cgp` binary, whose errors are `anyhow`'s.
pub struct CargoCgp;

delegate_components! {
    CargoCgp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        EnvReaderComponent: ReadOsEnv,
        ProcessRunnerComponent: RunOsProcess,
    }
}

check_components! {
    <'a> CargoCgp {
        EnvReaderComponent,
        ProcessRunnerComponent,
        ErrorTypeProviderComponent,
        [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: [
            io::Error,
            FromUtf8Error,
            JoinPathsError,
            FormattedArguments<'a>,
        ],
        [ErrorWrapperComponent, ErrorWrapperWithContextComponent]: FormattedArguments<'a>,
    }
}
