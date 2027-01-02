//! Tests for `update`'s pure logic: the sparse-index path convention
//! ([`sparse_index_path`]), version extraction ([`parse_versions`]), and the
//! channel-preserving update selection ([`CanSelectUpdate`]).

use std::path::Path;

use cargo_cgp_front_end::{
    CanReportError as _, CanSelectUpdate, frontend_install_args, parse_versions, sparse_index_path,
};

use crate::front_end::support::OsFrontEnd;

fn versions(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn sparse_paths_follow_the_registry_convention() {
    assert_eq!(sparse_index_path("a"), "1/a");
    assert_eq!(sparse_index_path("ab"), "2/ab");
    assert_eq!(sparse_index_path("abc"), "3/a/abc");
    assert_eq!(sparse_index_path("cargo-cgp"), "ca/rg/cargo-cgp");
    assert_eq!(sparse_index_path("serde_json"), "se/rd/serde_json");
    assert_eq!(sparse_index_path("Cargo-CGP"), "ca/rg/cargo-cgp"); // lowercased
}

#[test]
fn parses_versions_skipping_yanked_and_junk() {
    let body = "\
{\"name\":\"cargo-cgp\",\"vers\":\"0.1.0\",\"yanked\":false}
{\"name\":\"cargo-cgp\",\"vers\":\"0.1.1\",\"yanked\":true}
{\"name\":\"cargo-cgp\",\"vers\":\"0.2.0\",\"yanked\":false}
not json
";
    assert_eq!(parse_versions(body), versions(&["0.1.0", "0.2.0"]));
}

// Property: from a stable version, `select_update` gives the highest stable version above it.
#[test]
fn stable_install_updates_to_the_highest_stable_ignoring_prereleases() {
    // The core requirement: v0.1.0 → v0.1.1, never v0.1.2-alpha.
    let vs = versions(&["0.1.0", "0.1.1", "0.1.2-alpha", "0.2.0-beta.1"]);
    assert_eq!(
        OsFrontEnd::select_update(&vs, "0.1.0").unwrap(),
        Some("0.1.1".to_owned())
    );
}

// Property: from a stable version, a pre-release is never given, also when nothing else is newer.
#[test]
fn stable_install_with_only_prereleases_ahead_does_not_update() {
    // A higher pre-release exists but no newer stable: stay put.
    let vs = versions(&["0.1.0", "0.1.1-alpha", "0.2.0-alpha"]);
    assert_eq!(OsFrontEnd::select_update(&vs, "0.1.0").unwrap(), None);
}

// Property: from a pre-release, the release that it previewed counts as newer.
#[test]
fn prerelease_install_updates_to_the_release_it_previewed() {
    // v0.1.0-alpha → v0.1.0: semver orders the release above its own pre-release, and a
    // pre-release install must be able to reach it, or it is stranded on pre-releases.
    let vs = versions(&["0.1.0-alpha", "0.1.0"]);
    assert_eq!(
        OsFrontEnd::select_update(&vs, "0.1.0-alpha").unwrap(),
        Some("0.1.0".to_owned())
    );
}

// Property: from a pre-release, `select_update` gives the highest version above it, of either kind.
#[test]
fn prerelease_install_updates_to_the_highest_version_of_either_kind() {
    // A pre-release install takes the newest version, whichever kind it is.
    let vs = versions(&["0.1.0-alpha", "0.1.1-alpha", "0.1.0", "0.1.1"]);
    assert_eq!(
        OsFrontEnd::select_update(&vs, "0.1.0-alpha").unwrap(),
        Some("0.1.1".to_owned())
    );
    let vs = versions(&["0.1.0-alpha", "0.1.0", "0.2.0-alpha"]);
    assert_eq!(
        OsFrontEnd::select_update(&vs, "0.1.0-alpha").unwrap(),
        Some("0.2.0-alpha".to_owned())
    );
}

// Property: from a pre-release, a version that is not above it is never given.
#[test]
fn prerelease_install_never_moves_to_an_older_version() {
    // Taking any kind of version must not turn into a downgrade.
    let vs = versions(&["0.0.9", "0.1.0-alpha", "0.1.0-0"]);
    assert_eq!(OsFrontEnd::select_update(&vs, "0.1.0-alpha").unwrap(), None);
}

// Property: from a stable version, a version that is not above it is never given.
#[test]
fn no_newer_version_does_not_update() {
    let vs = versions(&["0.1.0", "0.0.9"]);
    assert_eq!(OsFrontEnd::select_update(&vs, "0.1.0").unwrap(), None);
    // Refuses a downgrade even if only older versions exist.
    assert_eq!(
        OsFrontEnd::select_update(&versions(&["0.0.9"]), "0.1.0").unwrap(),
        None
    );
}

// Property: a current version that `semver` cannot read is an error that names it, with `semver`'s
//   own as the cause.
#[test]
fn invalid_current_version_errors() {
    let error = OsFrontEnd::select_update(&versions(&["0.1.0"]), "not-a-version").unwrap_err();
    assert_eq!(
        OsFrontEnd.error_report(&error),
        "error: `not-a-version` is not a valid semver version\n\n\
         Caused by:\n  unexpected character 'n' while parsing major version number"
    );
}

#[test]
fn reinstalls_the_front_end_locked_at_the_chosen_version_in_its_root() {
    assert_eq!(
        frontend_install_args("0.2.0", Path::new("/opt/tools")),
        [
            "install",
            "cargo-cgp",
            "--version",
            "0.2.0",
            "--locked",
            "--root",
            "/opt/tools"
        ]
    );
}
