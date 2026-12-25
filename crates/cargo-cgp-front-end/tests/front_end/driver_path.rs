//! Tests for locating the driver ([`cargo_cgp_front_end::CanLocateDriver`]) and naming it in
//! messages.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use cargo_cgp_front_end::{CanLocateDriver as _, DriverLocation, DriverOrigin};

use crate::front_end::support::OsFrontEnd;

const DRIVER: &str = "cargo-cgp-driver";

/// A fresh directory under the system temp directory, unique to this test and process, and removed
/// on drop so a failing assertion still cleans up.
struct Scratch(PathBuf);

impl Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<OsStr> for Scratch {
    fn as_ref(&self) -> &OsStr {
        self.0.as_os_str()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!(
        "cargo-cgp-driver-path-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("creating a scratch directory");
    Scratch(dir)
}

fn with_driver(dir: &Path) -> PathBuf {
    let driver = dir.join(DRIVER);
    fs::write(&driver, "").expect("writing a stand-in driver");
    driver
}

#[test]
fn the_override_wins() {
    let front_end = scratch("override");
    with_driver(&front_end);

    let located = OsFrontEnd.locate_driver(
        Some(OsString::from("/opt/driver")),
        Some(&front_end),
        None,
        DRIVER,
    );
    assert_eq!(
        located,
        DriverLocation {
            path: "/opt/driver".into(),
            origin: DriverOrigin::Override,
        }
    );
    assert_eq!(
        located.describe(),
        "the cargo-cgp-driver at /opt/driver (from CARGO_CGP_DRIVER)"
    );
}

#[test]
fn a_sibling_comes_before_path() {
    let front_end = scratch("sibling");
    let elsewhere = scratch("sibling-path");
    let sibling = with_driver(&front_end);
    with_driver(&elsewhere);

    let path_var = std::env::join_paths([&elsewhere]).unwrap();
    let located = OsFrontEnd.locate_driver(None, Some(&front_end), Some(&path_var), DRIVER);
    assert_eq!(located.path, sibling);
    assert_eq!(located.origin, DriverOrigin::Sibling);
    assert_eq!(
        located.describe(),
        format!(
            "the cargo-cgp-driver at {} (beside cargo-cgp)",
            sibling.display()
        )
    );
}

#[test]
fn path_is_searched_when_no_sibling_exists() {
    let front_end = scratch("on-path");
    let empty = scratch("on-path-empty");
    let elsewhere = scratch("on-path-bin");
    let found = with_driver(&elsewhere);

    let path_var = std::env::join_paths([&empty, &elsewhere]).unwrap();
    let located = OsFrontEnd.locate_driver(None, Some(&front_end), Some(&path_var), DRIVER);
    assert_eq!(located.path, found);
    assert_eq!(located.origin, DriverOrigin::Path);
    assert_eq!(
        located.describe(),
        format!(
            "the cargo-cgp-driver at {} (found on PATH, since none is beside cargo-cgp)",
            found.display()
        )
    );
}

#[test]
fn a_driver_found_nowhere_keeps_the_bare_name() {
    let front_end = scratch("missing");
    let empty = scratch("missing-path");

    let path_var = std::env::join_paths([&empty]).unwrap();
    let located = OsFrontEnd.locate_driver(None, Some(&front_end), Some(&path_var), DRIVER);
    assert_eq!(located.path, PathBuf::from(DRIVER));
    assert_eq!(located.origin, DriverOrigin::Missing);
    assert_eq!(
        located.describe(),
        "the cargo-cgp-driver (none is beside cargo-cgp or on PATH)"
    );
}
