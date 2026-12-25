//! A bare `Error` used without `#[use_type]`, beside another type that nothing declares.
//!
//! Name resolution reports an `E0425` for `Settings` and one for `Error`. The component requires
//! `HasErrorType` of the context, which explains the bare `Error`, so the tool turns that error
//! into `[CGP-E035]`. No requirement explains `Settings`, which is a mistake of its own, so rustc's
//! error for it stays.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<String, Error>;
}

#[cgp_impl(new LoadNothing)]
impl Loader {
    fn load(&self) -> Result<String, Error> {
        let settings: Option<Settings> = None;
        Ok(String::new())
    }
}

fn main() {}
