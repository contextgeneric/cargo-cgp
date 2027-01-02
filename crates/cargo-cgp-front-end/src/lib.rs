#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod args;
mod check;
mod config;
mod effect;
mod exit;
mod expand;
mod help;
mod install;
mod launch;
mod report;
mod run;
mod setup;
mod stdout;
mod toolchain;
mod update;

pub use args::{CanDecodeArgs, strip_subcommand};
pub use config::PINNED_TOOLCHAIN;
pub use effect::{
    CanFetchIndex, CanFindFile, CanLocateSelf, CanReadEnv, CanReadEnvText, CanRunProcess,
    CanStoreExpansion, CanTellUser, EnvReader, EnvReaderComponent, ExpansionStore,
    ExpansionStoreComponent, FetchCratesIoIndex, FileFinder, FileFinderComponent, FindOsFile,
    IndexFetcher, IndexFetcherComponent, LocateCurrentExe, OutputMode, PrintToOsStreams,
    ProcessOutput, ProcessRequest, ProcessRunner, ProcessRunnerComponent, ReadOsEnv, RunOsProcess,
    SelfLocator, SelfLocatorComponent, StoreExpansionInTemp, UserTeller, UserTellerComponent,
};
pub use exit::exit_code;
pub use expand::{
    CanTakeItem, ExpansionDir, asks_for_help, expansion_exit_code, forwards_profile, read_expansion,
};
pub use help::{
    expand_help_text, help_text, is_help_flag, is_version_flag, setup_help_text, update_help_text,
    version_text,
};
pub use launch::{
    BuildDirs, CanFindSysroot, CanJoinDylibPath, CanJudgeToolchain, CanLocateDriver,
    DYLIB_PATH_VAR, DriverLocation, DriverOrigin, FlagScan, PreflightFailure, cargo_invocation,
    cgp_build_dirs, evaluate, failure_message, format_stderr, forwarded_config,
    forwarded_manifest_path, forwards_target_dir, judge_driver_answer, metadata_query_args,
    parse_build_dirs, scan_flag, split_forwarded, sysroot_command, workspace_wrapper_warning,
};
pub use report::{
    CanReportError, ErrorReporter, ErrorReporterComponent, INSTALL_RUSTUP_HELP, RUN_SETUP_HELP,
    ReportAnyhowChain, quoted_output, status, warning,
};
pub use run::{CanDispatch, CanRunFrontEnd};
pub use setup::driver_install_args;
pub use stdout::write_output;
pub use toolchain::{HasToolchainErrorType, ToolchainError};
pub use update::{CanSelectUpdate, frontend_install_args, parse_versions, sparse_index_path};
