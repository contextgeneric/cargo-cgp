//! Where a compilation outside cargo finds `cgp`.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

// The dependency has cargo fetch `cgp`, also where a run builds this crate alone. The code reads
// only the files that cargo makes of it.
use cgp as _;
use serde_json::Value;

/// The rustc flags by which a source can `use cgp`: the library itself, and each directory that
/// holds a crate it depends on.
///
/// The first call has cargo build `cgp` with the toolchain of this crate, and report every file.
pub fn cgp_flags() -> &'static [String] {
    static FLAGS: OnceLock<Vec<String>> = OnceLock::new();
    FLAGS.get_or_init(|| {
        // `--frozen` keeps a test off the network and away from the lock file. Cargo fetched `cgp`
        // to build this crate.
        let output = Command::new(env!("CARGO"))
            .args(["build", "--frozen", "--quiet", "--package=cgp"])
            .arg("--message-format=json")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .stderr(Stdio::inherit())
            .output()
            .unwrap_or_else(|error| panic!("running cargo to build `cgp`: {error}"));
        assert!(output.status.success(), "cargo failed to build `cgp`");
        flags_of(&String::from_utf8_lossy(&output.stdout))
    })
}

/// The flags for the artifacts that cargo's JSON `messages` list.
///
/// Only the files that rustc reads from a dependency count: a library's `.rmeta`, since its `.rlib`
/// holds no more than a stub of the metadata, and a procedural macro's dynamic library.
fn flags_of(messages: &str) -> Vec<String> {
    let mut dirs = BTreeSet::new();
    let mut flags = Vec::new();
    for message in messages.lines() {
        let message: Value = serde_json::from_str(message)
            .unwrap_or_else(|error| panic!("cargo wrote `{message}`, which is no JSON: {error}"));
        let is_cgp = message["target"]["name"] == "cgp";
        for file in message["filenames"].as_array().into_iter().flatten() {
            let path = Path::new(file.as_str().unwrap_or_default());
            let extension = path.extension().and_then(|extension| extension.to_str());
            if !matches!(extension, Some("rmeta" | "so" | "dylib" | "dll")) {
                continue;
            }
            if is_cgp {
                flags.push(format!("--extern=cgp={}", path.display()));
            }
            if let Some(dir) = path.parent() {
                dirs.insert(format!("-Ldependency={}", dir.display()));
            }
        }
    }
    flags.extend(dirs);
    flags
}
