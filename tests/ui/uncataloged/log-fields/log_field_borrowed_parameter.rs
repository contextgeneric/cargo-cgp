//! Log fields that are parameters with a lifetime of the function inside their type: an `Option`, a
//! slice, a `Vec`, a struct, and a trait object that leave it out, and an `Option` whose lifetime
//! the method declares.
//!
//! The tool should word each as `[CGP-E083]`, with the lifetime left out of the type or written as
//! `'_`. In `log_beside`, the field that can be logged holds such a lifetime too, and only the
//! other one should be named.
//!
//! Today, the tool panics on each of these types. rustc's error stays, with a note on an internal
//! error.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: usability
//@codes: none

use core::fmt::{Arguments, Debug};

use cgp::prelude::*;

#[derive(Debug)]
pub struct Name<'a>(pub &'a str);

pub struct User;

#[cgp_fn]
#[handle_log]
pub fn log_option(&self, nick: Option<&str>) {
    log_info!(nick = nick; "option");
}

#[cgp_fn]
#[handle_log]
pub fn log_slice(&self, names: &[&str]) {
    log_info!(names = names; "slice");
}

#[cgp_fn]
#[handle_log]
pub fn log_vec(&self, names: Vec<&str>) {
    log_info!(names = names; "vec");
}

#[cgp_fn]
#[handle_log]
pub fn log_struct(&self, name: Name<'_>) {
    log_info!(name = name; "struct");
}

#[cgp_fn]
#[handle_log]
pub fn log_object(&self, shown: &dyn Debug) {
    log_info!(shown = shown; "object");
}

#[cgp_fn]
#[handle_log]
pub fn log_beside(&self, text: Arguments<'_>, user: &User) {
    log_info!(text = text, user = user; "beside");
}

#[cgp_component(Recorder)]
pub trait CanRecord {
    fn record<'a>(&self, nick: Option<&'a str>) -> Option<&'a str>;
}

#[cgp_impl(new LogNick)]
#[handle_log]
impl Recorder {
    fn record<'a>(&self, nick: Option<&'a str>) -> Option<&'a str> {
        log_info!(nick = nick; "declared");
        nick
    }
}

fn main() {}
