//! A getter trait whose owned return is `Option<String>`.
//!
//! `#[cgp_auto_getter]` copies an owned return through `copy_value`, which requires the trait's
//! declared return type to be `Copy`. `Option<String>` is not `Copy`, so rustc reports
//! `String: Copy` at the attribute, with notes that `Option<String>` needs it for `copy_value`.
//! The tool reads it as `[CGP-E071]` on the getter `nick` and its return type `Option<String>`.
//! Its help says to return `Option<&str>`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: acceptable
//@codes: CGP-E071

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
