//! A getter trait with three owned returns, two of which are not `Copy`.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires the return
//! type to be `Copy`. `age` returns a `u64`, which is `Copy`, while `name` returns a `String` and
//! `nick` an `Option<String>`. rustc reports one `String: Copy` at the attribute for the two, with
//! a note that names `Option<String>`. The tool reads it as `[CGP-E071]` on the getters `name` and
//! `nick`, with a help for each, and leaves `age` out.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: acceptable
//@codes: CGP-E071

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasProfile {
    fn name(&self) -> String;

    fn age(&self) -> u64;

    fn nick(&self) -> Option<String>;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub age: u64,
    pub nick: Option<String>,
}

fn main() {
    let app = App {
        name: "a".to_owned(),
        age: 1,
        nick: None,
    };
    let _ = (app.name(), app.age(), app.nick());
}
