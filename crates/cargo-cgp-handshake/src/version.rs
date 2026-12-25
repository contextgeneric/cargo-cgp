//! What a driver's `--version` reports, written by the driver and read by the front end.

/// The driver's name, which opens the record.
const DRIVER: &str = "cargo-cgp-driver";

/// The key of the line that names the compiler that built the driver.
const BUILT_AGAINST_KEY: &str = "built-against-rustc:";

/// The identity a `cargo-cgp-driver --version` reports, parsed from its output: the two fields the
/// front end's preflight compares. The driver also prints its `pinned-toolchain:`, for a reader;
/// the preflight names the toolchain it queried instead, which `CARGO_CGP_TOOLCHAIN` can change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverVersion {
    /// The driver crate's version, which must equal the front-end's exactly.
    pub tool_version: String,
    /// The `rustc --version` line of the compiler that built the driver, which must equal the
    /// installed pinned toolchain's `rustc --version`.
    pub built_against_rustc: String,
}

/// The record that the driver prints for `--version`: its name and version on the first line, then
/// one `key: value` line for the toolchain it is pinned to and one for the compiler that built it.
/// That last value contains spaces, hence one field per line rather than one packed line.
///
/// Property: for all v and toolchains t, `parse_driver_version(&version_record(&v, t)) == Some(v)`.
///
/// Precondition: no value holds a line break or has white space at an end, and the version is not
/// empty.
pub fn version_record(version: &DriverVersion, pinned_toolchain: &str) -> String {
    let DriverVersion {
        tool_version,
        built_against_rustc,
    } = version;
    format!(
        "{DRIVER} {tool_version}\n\
         pinned-toolchain: {pinned_toolchain}\n\
         {BUILT_AGAINST_KEY} {built_against_rustc}"
    )
}

/// Parse the driver's `--version` output, a [`version_record`], into a [`DriverVersion`]. Returns
/// `None` if the shape is not what the tool's driver prints (an old or foreign binary).
pub fn parse_driver_version(output: &str) -> Option<DriverVersion> {
    let mut lines = output.lines();

    let tool_version = lines.next()?.strip_prefix(DRIVER)?.trim().to_owned();
    if tool_version.is_empty() {
        return None;
    }

    let built_against_rustc = lines
        .find_map(|line| line.strip_prefix(BUILT_AGAINST_KEY))?
        .trim()
        .to_owned();

    Some(DriverVersion {
        tool_version,
        built_against_rustc,
    })
}
