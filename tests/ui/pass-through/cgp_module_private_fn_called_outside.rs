//! A `#[cgp_module]` function without `pub`, called from outside the module.
//!
//! A module's private functions become methods of a private trait. So `App { max: 3 }.limit()` from
//! outside the module fails with rustc's `E0599`, "no method named `limit` found". Its help says
//! that the trait that defines the method is implemented but not reachable. The fix makes the
//! function `pub`.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

#[cgp_module]
pub mod limits {
    fn limit(&self, #[implicit] max: u32) -> u32 {
        max
    }
}

#[derive(HasField)]
pub struct App {
    pub max: u32,
}

fn main() {
    let _ = App { max: 3 }.limit();
}
