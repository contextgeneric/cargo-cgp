//! Tests that a context chooses the type of the front end's errors.

use std::env::JoinPathsError;
use std::fmt::Display;
use std::io;
use std::string::FromUtf8Error;

use cargo_cgp_front_end::{
    CanRunFrontEnd as _, EnvReaderComponent, ExpansionStoreComponent, FetchCratesIoIndex,
    FileFinderComponent, FindOsFile, IndexFetcherComponent, LocateCurrentExe, PrintToOsStreams,
    ProcessRunnerComponent, ReadOsEnv, RunOsProcess, SelfLocatorComponent, StoreExpansionInTemp,
    UserTellerComponent,
};
use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::extra::error::DiscardDetail;
use cgp::prelude::*;

/// Raises an error as its text.
#[cgp_impl(new RaiseAsText)]
#[use_type(HasErrorType.{Error = String})]
impl<Source: Display> ErrorRaiser<Source> {
    fn raise_error(error: Source) -> Error {
        error.to_string()
    }
}

/// Raises a formatted message as its text.
#[cgp_impl(new RaiseMessageAsText)]
#[use_type(HasErrorType.{Error = String})]
impl<'a> ErrorRaiser<FormattedArguments<'a>> {
    fn raise_error(message: FormattedArguments<'a>) -> Error {
        message.arguments.to_string()
    }
}

/// A front end whose errors are plain text. Its table lists each source that the front end raises.
struct TextErrors;

delegate_components! {
    TextErrors {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        ErrorWrapperComponent: DiscardDetail,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseMessageAsText,
        @ErrorRaiserComponent.{
            io::Error,
            FromUtf8Error,
            JoinPathsError,
            semver::Error,
            ureq::Error,
        }: RaiseAsText,
        EnvReaderComponent: ReadOsEnv,
        ExpansionStoreComponent: StoreExpansionInTemp,
        FileFinderComponent: FindOsFile,
        IndexFetcherComponent: FetchCratesIoIndex,
        ProcessRunnerComponent: RunOsProcess,
        SelfLocatorComponent: LocateCurrentExe,
        UserTellerComponent: PrintToOsStreams,
    }
}

// Property: every subcommand runs on a context whose error is not `anyhow`'s, and the error that
//   comes back is the context's. The call compiles only when no function of a subcommand is tied to
//   another type of error.
#[test]
fn the_context_chooses_the_type_of_the_errors() {
    let result: Result<i32, String> = TextErrors.run(vec!["cargo-cgp".into(), "frobnicate".into()]);
    let error = result.expect_err("no such command");
    assert!(
        error.starts_with("no such command: `frobnicate`"),
        "{error}"
    );
}
