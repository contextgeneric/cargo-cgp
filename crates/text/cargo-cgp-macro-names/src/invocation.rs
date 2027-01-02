//! The macro that an expansion's path names.

/// Whether `path`, a macro invocation's path as the compiler records it in an expansion
/// (`check_components`, or `cgp::prelude::check_components` for a call written by its path), names
/// the macro `name`: its last segment is `name` exactly. A crate's own macro whose name only ends
/// the same way, such as `table_check_components`, is a different macro.
pub fn invokes_macro(path: &str, name: &str) -> bool {
    path.rsplit("::").next() == Some(name)
}
