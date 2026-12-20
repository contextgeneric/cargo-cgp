//! A getter trait whose owned return is `Option<String>`.
//!
//! `#[cgp_auto_getter]` copies an owned return through `copy_value`, which requires the trait's
//! declared return type to be `Copy`. `Option<String>` is not `Copy`, so rustc reports
//! `String: Copy` at the attribute, with notes that `Option<String>` needs it for `copy_value`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasNick {
    fn nick(&self) -> Option<String>;
}

#[derive(HasField)]
pub struct App {
    pub nick: Option<String>,
}

fn main() {
    let app = App { nick: None };
    let _ = app.nick();
}
