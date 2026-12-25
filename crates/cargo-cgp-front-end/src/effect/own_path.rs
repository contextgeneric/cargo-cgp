//! Finding the front end's own executable.

use std::path::PathBuf;
use std::{env, io};

use cgp::prelude::*;

/// Finding the running front end's executable.
#[cgp_component(SelfLocator)]
pub trait CanLocateSelf {
    /// The path of the running executable. Read it before the file is replaced: on Linux the path
    /// of a replaced one ends in ` (deleted)`.
    fn current_exe(&self) -> io::Result<PathBuf>;
}

/// Asks the operating system for the running executable.
#[cgp_impl(new LocateCurrentExe)]
impl SelfLocator {
    fn current_exe(&self) -> io::Result<PathBuf> {
        env::current_exe()
    }
}
