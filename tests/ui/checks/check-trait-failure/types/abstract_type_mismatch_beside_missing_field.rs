//! A provider that needs an abstract type to be another one, and a field that the context lacks.
//!
//! `LoadFromPath` works with `String` errors, while `App` wires its error type to `u32`. It also
//! reads `path`, which `App` does not declare. The tool reports the missing `path` alone, and the
//! mistake on the error type shows once `path` is added.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<String, Error>;
}

#[cgp_impl(new LoadFromPath)]
#[use_type(HasErrorType.{Error = String})]
impl Loader {
    fn load(&self, #[implicit] path: &str) -> Result<String, Error> {
        if path.is_empty() {
            return Err("empty path".to_owned());
        }
        Ok(path.to_owned())
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<u32>,
        LoaderComponent: LoadFromPath,
    }
}

check_components! {
    App {
        LoaderComponent,
    }
}

fn main() {}
