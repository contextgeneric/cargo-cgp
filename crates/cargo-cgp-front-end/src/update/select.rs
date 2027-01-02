//! Choosing the version an update moves to.

use cgp::prelude::*;
use semver::Version;

/// Pick the highest version that `current`'s channel allows and that is strictly newer than
/// it, or `None` when there is nothing to move to. A stable current (no pre-release) considers
/// only stable candidates, so it never jumps to a pre-release. A pre-release current considers
/// every candidate, pre-release or stable: semver orders `1.1.0-beta` below `1.1.0`, so a
/// pre-release install reaches the release it previewed, and moves on from there.
#[cgp_fn(CanSelectUpdate)]
#[handle_error]
pub fn select_update(versions: &[String], current: &str) -> Result<Option<String>, Error> {
    let current = Version::parse(current)
        .raise_and_wrap_error::<semver::Error>("`{current}` is not a valid semver version")?;
    let accepts_prerelease = !current.pre.is_empty();

    let best = versions
        .iter()
        .filter_map(|version| Version::parse(version).ok())
        .filter(|version| accepts_prerelease || version.pre.is_empty())
        .filter(|version| *version > current)
        .max();

    Ok(best.map(|version| version.to_string()))
}
