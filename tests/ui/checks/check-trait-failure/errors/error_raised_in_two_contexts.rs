//! One error type without an error kind that a provider raises in two contexts.
//!
//! `LoadThrough` raises its error on the context and on `Backend`, and both wire the raiser
//! `RaiseByKind`, which needs the error's kind. `ConfigError` has none. That is one mistake, and
//! the tree shows each of the two ways to it. The output counts two root causes, and states the
//! same sentence for each.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E132

use cgp::core::base::traits::ErrorImplKind;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;

#[cgp_impl(new RaiseByKind)]
#[use_type(HasErrorType.{Error = String})]
impl<E: ErrorImplKind> ErrorRaiser<E> {
    fn raise_error(_error: E) -> String {
        String::new()
    }
}

#[cgp_component(Loader)]
pub trait CanLoad<E> {
    fn load(&self, error: E);
}

#[cgp_impl(new LoadThrough)]
#[uses(CanRaiseError<E>)]
impl<E> Loader<E>
where
    Backend: CanRaiseError<E>,
{
    fn load(&self, _error: E) {}
}

#[derive(Debug)]
pub struct ConfigError {
    pub line: u32,
}

pub struct Backend;
delegate_components! {
    Backend {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseByKind,
    }
}

pub struct App;
delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseByKind,
        LoaderComponent: LoadThrough,
    }
}
check_components! { App { LoaderComponent: ConfigError, } }
fn main() {}
