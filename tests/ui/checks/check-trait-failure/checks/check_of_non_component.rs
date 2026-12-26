//! A check entry for a type that is no component's key.
//!
//! `NotAKey` keys no provider trait. The tool says that the check names no component, and asks for
//! the key that `#[cgp_component]` defines, in place of the generated bound
//! `CanUseComponent<NotAKey>` that rustc names.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E062

use cgp::prelude::*;

pub struct NotAKey;

pub struct App;

// MISTAKE: `NotAKey` is no component's key.
check_components! {
    App {
        NotAKey,
    }
}

fn main() {}
