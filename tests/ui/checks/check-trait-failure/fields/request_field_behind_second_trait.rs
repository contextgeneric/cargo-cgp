//! Two needs of a request type behind blanket impls, which the walk does not follow there.
//!
//! `Login` lacks the field `user`, which `HasUser` reads. The provider asks for `HasOwner`, whose
//! impl for any type requires `HasUser` in turn. `Logout` has a field `user` of the type `u64`, and
//! the function `hello` reads it as a `&str`, which needs `u64: AsRef<str>`. The headlines name
//! these two needs in the compiler's words, and both chains end at the bound of the provider. So
//! nothing calls `user` a missing field of `Login`, or names the field of `Logout`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E101 CGP-E102 CGP-E103 CGP-E117

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasUser {
    fn user(&self) -> &String;
}

pub trait HasOwner {
    fn owner(&self) -> String;
}

impl<Request: HasUser> HasOwner for Request {
    fn owner(&self) -> String {
        self.user().clone()
    }
}

#[cgp_fn]
pub fn hello(&self, #[implicit] user: &str) -> String {
    format!("Hello, {user}!")
}

#[cgp_component(RequestHandler)]
pub trait CanHandle<Request> {
    fn handle(&self, request: &Request) -> String;
}

#[cgp_impl(new HandleForOwner)]
impl<Request: HasOwner> RequestHandler<Request> {
    fn handle(&self, request: &Request) -> String {
        request.owner()
    }
}

#[cgp_impl(new HandleWithHello)]
impl<Request: Hello> RequestHandler<Request> {
    fn handle(&self, request: &Request) -> String {
        request.hello()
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
        open RequestHandlerComponent;

        @RequestHandlerComponent.Login: HandleForOwner,
        @RequestHandlerComponent.Logout: HandleWithHello,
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
