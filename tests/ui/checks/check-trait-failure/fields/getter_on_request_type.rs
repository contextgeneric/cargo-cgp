//! A provider that needs a getter on its argument's type, which is no context.
//!
//! `Login` lacks the field `user`, and `Logout` has one of another type. The getter `HasUser` is
//! implemented by a macro, so its bound alone does not lead to the field. Each check names the
//! field on the request.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E004 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E112

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasUser {
    fn user(&self) -> &String;
}

#[cgp_component(RequestHandler)]
pub trait CanHandle<Request> {
    fn handle(&self, request: &Request) -> String;
}

#[cgp_impl(new HandleForUser)]
impl<Request: HasUser> RequestHandler<Request> {
    fn handle(&self, request: &Request) -> String {
        request.user().clone()
    }
}

#[derive(HasField)]
pub struct Login {
    pub password: String,
}

#[derive(HasField)]
pub struct Logout {
    pub user: u64,
}

pub struct App;

delegate_components! {
    App {
        RequestHandlerComponent: HandleForUser,
    }
}

check_components! {
    App {
        RequestHandlerComponent: [
            Login,
            Logout,
        ],
    }
}

fn main() {}
