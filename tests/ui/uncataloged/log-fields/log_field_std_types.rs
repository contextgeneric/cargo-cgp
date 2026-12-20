//! Log fields of common standard-library types, one `#[handle_log]` function each.
//!
//! `Vec<String>`, `Option<String>`, and `PathBuf` are not `LogValue`s, while `String` is. So the
//! first three functions each fail with rustc's `E0277`, and `log_text` compiles. The tool passes
//! the three errors through. The fix logs each through `Debug`, as `?names`, `?nick`, and `?path`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use std::path::PathBuf;

use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn log_names(&self, names: &Vec<String>) {
    log_info!(names = names; "names");
}

#[cgp_fn]
#[handle_log]
pub fn log_nick(&self, nick: &Option<String>) {
    log_info!(nick = nick; "nick");
}

#[cgp_fn]
#[handle_log]
pub fn log_path(&self, path: &PathBuf) {
    log_info!(path = path; "path");
}

#[cgp_fn]
#[handle_log]
pub fn log_text(&self, text: &String) {
    log_info!(text = text; "text");
}
fn main() {}
