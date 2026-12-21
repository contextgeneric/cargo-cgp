//! Log fields of common standard-library types, one `#[handle_log]` function each.
//!
//! `Vec<String>`, `Option<String>`, and `PathBuf` are not `LogValue`s, while `String` is. So the
//! first three functions each fail with rustc's `E0277`, and `log_text` compiles. The tool rewords
//! each as `[CGP-E083]`, with the help to log it through `Debug`: `?names`, `?nick`, and `?path`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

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
