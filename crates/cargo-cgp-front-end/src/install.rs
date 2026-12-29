//! What `setup` and `update` ask of `cargo install`: the arguments, and the root.

use std::ffi::OsString;
use std::path::Path;

/// The `cargo install` arguments that install `crate_name` at `version`, into `root` when one is
/// given. `--locked` builds the published lockfile, the dependency versions the release was tested
/// with, instead of re-resolving to the newest compatible ones.
pub fn cargo_install_args(crate_name: &str, version: &str, root: Option<&Path>) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["install", crate_name, "--version", version, "--locked"]
        .into_iter()
        .map(OsString::from)
        .collect();
    if let Some(root) = root {
        args.push("--root".into());
        args.push(root.into());
    }
    args
}

/// The `--root` with which `cargo install` puts a program into `dir`, or `None` when no root does.
///
/// Cargo places programs in `<root>/bin`, so a directory named `bin`, such as `~/.cargo/bin`, has
/// its parent as the root, and any other directory has none.
pub fn install_root_of(dir: &Path) -> Option<&Path> {
    if dir.file_name()? == "bin" {
        dir.parent()
    } else {
        None
    }
}
