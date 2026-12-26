//! A bare owned `#[implicit]` argument that copies a `String` field of another argument.
//!
//! `#[implicit(in request)] name: String` reads the field from `request` through `CopyField`,
//! whose `ValueGetter` impl requires the field's type to be `Copy`. The context `App` has a `name`
//! of its own, so a clone without the `in` would compile and read the wrong field. The help
//! therefore keeps the `in`, and leaves the name of the argument open, since the error has only
//! its type.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E131

use cgp::prelude::*;

#[cgp_component(RequestReader)]
pub trait CanReadRequest<Request> {
    fn user_name(&self, request: &Request) -> String;
}

#[cgp_impl(new ReadUserName)]
impl<Request> RequestReader<Request> {
    fn user_name(&self, request: &Request, #[implicit(in request)] name: String) -> String {
        name
    }
}

#[derive(HasField)]
pub struct LoginRequest {
    pub name: String,
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        RequestReaderComponent: ReadUserName,
    }
}

check_components! {
    App {
        RequestReaderComponent: LoginRequest,
    }
}

fn main() {}
