//! Log fields whose type has a lifetime that is not the function's own: one of a local value, one
//! of a trait object, and one of a function pointer.
//!
//! The tool words each as `[CGP-E083]`, with the help to log it through `Debug`, which every one of
//! these types implements.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.

//@quality: acceptable
//@codes: CGP-E083

use core::fmt::Debug;

use cgp::prelude::*;

#[derive(Debug)]
pub struct Name<'a>(pub &'a str);

#[cgp_fn]
#[handle_log]
pub fn log_borrowed(&self, raw: &str) {
    let name = Name(raw);
    log_info!(name = name; "borrowed");
}

#[cgp_fn]
#[handle_log]
pub fn log_boxed(&self, shown: &Box<dyn Debug>) {
    log_info!(shown = shown; "boxed");
}

#[cgp_fn]
#[handle_log]
pub fn log_static(&self, shown: &(dyn Debug + 'static)) {
    log_info!(shown = shown; "static");
}

#[cgp_fn]
#[handle_log]
pub fn log_pointer(&self, run: fn(&str) -> u8) {
    log_info!(run = run; "pointer");
}

fn main() {}
