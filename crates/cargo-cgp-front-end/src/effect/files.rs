//! The files that the front end looks for, and the private directory of an expansion.

use std::io;
use std::path::Path;

use cgp::prelude::*;

use crate::expand::{ExpansionDir, read_expansion};

/// Telling whether a file exists.
#[cgp_component(FileFinder)]
pub trait CanFindFile {
    /// Whether `path` names a file, or a link to one. A directory is none, and neither is a path
    /// that cannot be looked up.
    fn is_file(&self, path: &Path) -> bool;
}

/// Looks in the file system.
#[cgp_impl(new FindOsFile)]
impl FileFinder {
    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }
}

/// Keeping the expansion that the driver writes until the front end has read it.
#[cgp_component(ExpansionStore)]
pub trait CanStoreExpansion {
    /// A new private directory for one expansion, which is removed when the value is dropped.
    fn create_expansion_dir(&self) -> io::Result<ExpansionDir>;

    /// The expansion that the driver wrote to `path`, or `None` when it wrote nothing.
    fn read_expansion(&self, path: &Path) -> Option<String>;
}

/// Keeps the expansion under the system temp directory.
#[cgp_impl(new StoreExpansionInTemp)]
impl ExpansionStore {
    fn create_expansion_dir(&self) -> io::Result<ExpansionDir> {
        ExpansionDir::create()
    }

    fn read_expansion(&self, path: &Path) -> Option<String> {
        read_expansion(path)
    }
}
