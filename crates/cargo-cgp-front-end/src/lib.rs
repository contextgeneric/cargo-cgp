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
mod launch;
mod report;
mod run;
mod setup;
mod stdout;
mod toolchain;
mod update;

pub use args::{strip_subcommand, utf8_args};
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
    ExpansionDir, asks_for_help, expansion_exit_code, forwards_profile, read_expansion, take_item,
};
pub use help::{
    expand_help_text, help_text, is_help_flag, is_version_flag, setup_help_text, update_help_text,
    version_text,
};
pub use launch::{
    CanFindSysroot, CanLocateDriver, DYLIB_PATH_VAR, DriverLocation, DriverOrigin, FlagScan,
    PreflightFailure, cargo_invocation, cgp_target_dir, dylib_search_path, evaluate,
    failure_message, format_stderr, forwarded_config, forwarded_manifest_path, forwards_target_dir,
    judge_driver_answer, metadata_query_args, parse_target_directory, scan_flag, split_forwarded,
    sysroot_command, toolchain_failure, workspace_wrapper_warning,
};
pub use report::{
    CanReportError, ErrorReporter, ErrorReporterComponent, INSTALL_RUSTUP_HELP, RUN_SETUP_HELP,
    ReportAnyhowChain, quoted_output, status, warning,
};
pub use run::{CanDispatch, CanRunFrontEnd};
pub use setup::driver_install_args;
pub use stdout::write_output;
pub use toolchain::ToolchainError;
pub use update::{frontend_install_args, parse_versions, select_update, sparse_index_path};
