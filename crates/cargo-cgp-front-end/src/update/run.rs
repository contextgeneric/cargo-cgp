//! Running an update from start to finish.

use std::io;

use cgp::prelude::*;

use crate::config::{FRONTEND_CRATE, TOOL_VERSION};
use crate::effect::{CanFetchIndex, CanLocateSelf, CanTellUser};
use crate::report::status;
use crate::update::{
    CanChooseUpdateRoot, CanReinstallFrontEnd, CanRunNewSetup, CanSelectUpdate, parse_versions,
};

/// Find a newer in-channel version and, if there is one, reinstall the front-end where it is and
/// run the new `setup`. Returns the exit code to propagate.
#[cgp_fn(CanRunUpdate)]
#[handle_error]
#[uses(
    CanChooseUpdateRoot,
    CanReinstallFrontEnd,
    CanRunNewSetup,
    CanSelectUpdate,
    CanFetchIndex,
    CanLocateSelf,
    CanTellUser
)]
pub fn run_update(&self) -> Result<i32, Error> {
    let index = self.fetch_index(FRONTEND_CRATE)?;
    let versions = parse_versions(&index);

    let Some(latest) = Self::select_update(&versions, TOOL_VERSION)? else {
        self.print_message(&format!(
            "note: cargo-cgp v{TOOL_VERSION} is already up to date"
        ));
        return Ok(0);
    };

    // Resolve our own path before the reinstall replaces the file. On Linux `current_exe` reads
    // `/proc/self/exe`, which names a replaced binary as `<path> (deleted)`, a path that does not
    // exist; read beforehand, it is the path the new binary is installed at.
    let exe = self
        .current_exe()
        .raise_and_wrap_error::<io::Error>("failed to locate the cargo-cgp executable")?;
    let root = self.update_root(&exe, &latest)?;

    self.print_message(&status(
        "Updating",
        &format!("cargo-cgp v{TOOL_VERSION} to v{latest}"),
    ));
    self.reinstall_frontend(&latest, &root)?;

    // Hand off to the newly installed front-end's setup, which knows the new pinned
    // toolchain and provisions the matching driver.
    self.run_new_setup(&exe)
}
