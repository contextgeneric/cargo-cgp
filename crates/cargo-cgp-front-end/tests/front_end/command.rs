//! Tests for the wrapped-launch helpers that are pure enough to pin directly.

use cargo_cgp_front_end::{
    BuildDirs, cgp_build_dirs, forwarded_manifest_path, metadata_query_args, parse_build_dirs,
};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn dirs(target: &str, build: Option<&str>) -> BuildDirs {
    BuildDirs {
        target: target.into(),
        build: build.map(Into::into),
    }
}

// Property: the build directory is read only where it is another one than the target directory. A
//   cargo older than `build.build-dir` leaves the field out.
#[test]
fn reads_the_build_directories_from_cargo_metadata() {
    for (json, expected) in [
        (r#"{"target_directory":"/t","version":1}"#, dirs("/t", None)),
        (
            r#"{"target_directory":"/t","build_directory":"/t"}"#,
            dirs("/t", None),
        ),
        (
            r#"{"target_directory":"/t","build_directory":"/b"}"#,
            dirs("/t", Some("/b")),
        ),
    ] {
        assert_eq!(parse_build_dirs(json), Some(expected), "{json}");
    }
    assert_eq!(parse_build_dirs("not json"), None);
    assert_eq!(parse_build_dirs(r#"{"packages":[]}"#), None);
}

#[test]
fn the_metadata_query_sees_the_forwarded_config() {
    // A `build.target-dir` given with `--config` decides the target directory just as one in a
    // config file does, so the query must see it, in either spelling and in order.
    let query = metadata_query_args(&args(&[
        "--config",
        "build.target-dir=\"out\"",
        "--workspace",
        "--config=net.offline=true",
        "--manifest-path",
        "a/Cargo.toml",
    ]));
    assert_eq!(
        query,
        args(&[
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            "a/Cargo.toml",
            "--config",
            "build.target-dir=\"out\"",
            "--config",
            "net.offline=true",
        ])
    );
}

#[test]
fn the_metadata_query_ignores_arguments_after_a_separator() {
    // After `--`, arguments belong to rustc (`cargo cgp expand -- …`), not to cargo.
    let query = metadata_query_args(&args(&["--lib", "--", "--config", "x"]));
    assert_eq!(
        query,
        args(&["metadata", "--no-deps", "--format-version", "1"])
    );
    assert_eq!(
        forwarded_manifest_path(&args(&["--", "--manifest-path", "a/Cargo.toml"])),
        None
    );
}

#[test]
fn the_build_goes_to_the_cgp_subdirectories_or_the_relative_fallback() {
    assert_eq!(cgp_build_dirs(Some(dirs("/t", None))), dirs("/t/cgp", None));
    assert_eq!(
        cgp_build_dirs(Some(dirs("/t", Some("/b")))),
        dirs("/t/cgp", Some("/b/cgp"))
    );
    assert_eq!(cgp_build_dirs(None), dirs("target/cgp", None));
}
