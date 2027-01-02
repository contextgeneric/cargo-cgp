//! Log fields that are parameters with a lifetime of the function inside their type: an `Option`, a
//! slice, a `Vec`, a struct, and a trait object that leave it out, and an `Option` whose lifetime
//! the method declares.
//!
//! The tool words each as `[CGP-E083]`, with the lifetime left out of the type or written as `'_`,
//! and with the help to log it through `Debug`. In `log_beside`, the field that can be logged holds
//! such a lifetime too, and only the other one is named, without a help. The program compiles with
//! the `?` of each help, and without the field `user`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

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
