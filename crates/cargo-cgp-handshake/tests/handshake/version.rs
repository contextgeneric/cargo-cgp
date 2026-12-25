//! Tests for reading the driver's `--version` output ([`parse_driver_version`]).

use cargo_cgp_handshake::{DriverVersion, parse_driver_version};

/// The exact line format the driver prints (mirrors `cargo-cgp-driver`'s `version_string`).
const DRIVER_OUTPUT: &str = "cargo-cgp-driver 0.1.0\n\
     pinned-toolchain: nightly-2026-07-02\n\
     built-against-rustc: rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)";

fn sample() -> DriverVersion {
    parse_driver_version(DRIVER_OUTPUT).expect("driver output should parse")
}

#[test]
fn parses_driver_version() {
    let parsed = sample();
    assert_eq!(parsed.tool_version, "0.1.0");
    assert_eq!(
        parsed.built_against_rustc,
        "rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)"
    );
}

#[test]
fn rejects_foreign_first_line() {
    assert!(
        parse_driver_version("rustc 1.98.0\npinned-toolchain: x\nbuilt-against-rustc: y").is_none()
    );
}

#[test]
fn rejects_missing_fields() {
    assert!(parse_driver_version("cargo-cgp-driver 0.1.0\npinned-toolchain: x").is_none());
}
