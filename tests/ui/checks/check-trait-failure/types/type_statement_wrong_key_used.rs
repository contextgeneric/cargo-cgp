//! A `type` statement on a wrong key, beside a call that needs the type.
//!
//! `use std::fmt::Error;` takes the place of the key's short name, so the statement binds nothing,
//! and `App` still lacks its error type where `load` is called.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E063 CGP-E101 CGP-E104 CGP-E113

use std::fmt::Error;

use cgp::prelude::*;

#[derive(Debug)]
pub struct AppError;

pub struct App;

delegate_components! {
    App {
        type Error = AppError;
    }
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
pub fn load(&self) -> Result<(), Error> {
    Ok(())
}

fn main() {
    let _ = App.load();
}
