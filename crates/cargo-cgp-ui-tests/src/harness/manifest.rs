//! The worker crate's manifest.

use std::fs;
use std::path::Path;

use crate::paths::cgp_crate_dir;

/// The Git source by which `cgp-crates` names `cgp`, patched to the sibling checkout.
const CGP_GIT: &str = "https://github.com/contextgeneric/cgp";

/// Write the worker crate's `Cargo.toml`: a `cgp` path dependency plus a path
/// dependency on each auxiliary crate the current fixture declared (see
/// [`crate::auxiliary`]). The `[patch]` table points `cgp`'s Git source at the same
/// checkout, so a crate from `cgp-crates`, which names `cgp` by Git, builds against
/// it rather than a second `cgp`. A fixture without such a crate leaves the patch
/// unused, and cargo's `-q` keeps the resulting warning out of its output. The empty
/// `[workspace]` table stops cargo from folding the crate into the cargo-cgp
/// workspace above it.
///
/// Rewritten per fixture, because which auxiliary crates are needed varies by
/// fixture, but only when the content actually changes, so a run of ordinary
/// (no-aux) fixtures leaves the manifest untouched and never disturbs cargo's
/// fingerprints for the cached `cgp` build.
pub fn write_manifest(harness_crate: &Path, aux: &[(&str, &Path)]) {
    // The fixtures use the error providers that allocate, such as `DebugError`,
    // which `cgp` gates behind `alloc`. The throwaway crate is an ordinary `std`
    // crate, so it enables the feature.
    let cgp = cgp_crate_dir();
    let mut deps = format!(
        "cgp = {{ path = \"{}\", features = [\"alloc\"] }}\n",
        cgp.display()
    );
    for (name, dir) in aux {
        deps.push_str(&format!("{name} = {{ path = \"{}\" }}\n", dir.display()));
    }
    let manifest = format!(
        "[package]\n\
         name    = \"ui\"\n\
         version = \"0.0.0\"\n\
         edition = \"2024\"\n\
         publish = false\n\
         \n\
         [dependencies]\n\
         {deps}\
         \n\
         [patch.\"{CGP_GIT}\"]\n\
         cgp = {{ path = \"{}\" }}\n\
         \n\
         [workspace]\n",
        cgp.display()
    );

    let path = harness_crate.join("Cargo.toml");
    if fs::read_to_string(&path).ok().as_deref() != Some(manifest.as_str()) {
        fs::write(&path, manifest).expect("writing the throwaway manifest");
    }
}
