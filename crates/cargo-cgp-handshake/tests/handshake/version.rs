//! Tests for the driver's `--version` record: its writer ([`version_record`]) and its reader
//! ([`parse_driver_version`]).

use cargo_cgp_handshake::{DriverVersion, parse_driver_version, version_record};

/// The record's text, which a user reads as well as the front end.
#[test]
fn the_record_has_a_line_for_each_value() {
    let version = DriverVersion {
        tool_version: "0.1.0".to_owned(),
        built_against_rustc: "rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)".to_owned(),
    };
    assert_eq!(
        version_record(&version, "nightly-2026-07-02"),
        "cargo-cgp-driver 0.1.0\n\
         pinned-toolchain: nightly-2026-07-02\n\
         built-against-rustc: rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)"
    );
}

// Property: the round trip of `version_record`. The values include each part of the record itself,
//   so that a value which looks like another line is not read as that line, and empty ones where
//   the precondition allows them.
#[test]
fn the_front_end_reads_what_the_driver_writes() {
    let parts = [
        "0.1.0",
        "0.2.0-alpha.1",
        "rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)",
        "cargo-cgp-driver",
        "pinned-toolchain: x",
        "built-against-rustc: x",
    ];
    for tool_version in parts {
        for built_against_rustc in parts.into_iter().chain([""]) {
            for toolchain in parts.into_iter().chain([""]) {
                let version = DriverVersion {
                    tool_version: tool_version.to_owned(),
                    built_against_rustc: built_against_rustc.to_owned(),
                };
                let record = version_record(&version, toolchain);
                assert_eq!(parse_driver_version(&record), Some(version), "{record}");
            }
        }
    }
}

/// A driver that prints nothing, or its name alone, is an old or foreign binary.
#[test]
fn rejects_a_record_without_a_version() {
    for output in [
        "",
        "cargo-cgp-driver",
        "cargo-cgp-driver \npinned-toolchain: x\nbuilt-against-rustc: y",
    ] {
        assert_eq!(parse_driver_version(output), None, "{output:?}");
    }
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
