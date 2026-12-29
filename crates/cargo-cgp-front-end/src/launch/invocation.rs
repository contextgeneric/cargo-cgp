//! Assembling the argument list of a wrapped cargo command.

use std::ffi::OsString;

use crate::launch::build_dirs::{BuildDirs, build_dir_args};

/// Split the user's forwarded arguments at their first `--`: the arguments cargo reads, and the
/// ones after the separator, which cargo hands to rustc (`None` when there is no separator).
pub fn split_forwarded(args: &[String]) -> (&[String], Option<&[String]>) {
    match args.iter().position(|arg| arg == "--") {
        Some(separator) => (&args[..separator], Some(&args[separator + 1..])),
        None => (args, None),
    }
}

/// The arguments of `cargo <subcommand>`, in the order cargo reads them, with one `--` before
/// anything bound for rustc; see `cgp-knowledge-base/cargo-cgp/implementation/expand-command.md`.
pub fn cargo_invocation(
    subcommand: &str,
    forwarded_args: &[String],
    tool_cargo_args: &[String],
    build_dirs: Option<&BuildDirs>,
    tool_rustc_args: &[String],
) -> Vec<OsString> {
    let (cargo_args, rustc_args) = split_forwarded(forwarded_args);

    let mut args: Vec<OsString> = vec![subcommand.into()];
    args.extend(cargo_args.iter().map(OsString::from));
    args.extend(tool_cargo_args.iter().map(OsString::from));
    if let Some(build_dirs) = build_dirs {
        args.extend(build_dir_args(build_dirs));
    }

    if rustc_args.is_some() || !tool_rustc_args.is_empty() {
        args.push("--".into());
        args.extend(rustc_args.unwrap_or_default().iter().map(OsString::from));
        args.extend(tool_rustc_args.iter().map(OsString::from));
    }
    args
}
