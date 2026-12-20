//! A getter trait with three owned returns, two of which are not `Copy`.
//!
//! `#[cgp_auto_getter]` copies each owned return through `copy_value`, which requires the return
//! type to be `Copy`. `age` returns a `u64`, which is `Copy`. `name` returns a `String`, and `nick`
//! an `Option<String>`. rustc reports `String: Copy` at the attribute twice, once for each of them.
//! The second error's note names `Option<String>`. The tool reads them as one `[CGP-E071]` on the
//! getters `name` and `nick`, with a help for each. It leaves `age` out.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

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
