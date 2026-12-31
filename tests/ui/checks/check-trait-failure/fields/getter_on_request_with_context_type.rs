//! A getter on a request that returns an abstract type of the context, where the request lacks the
//! field.
//!
//! `App` gives the type `Credential`, so the field that `Login` lacks is the one cause there.
//! `Bare` does not wire the type, which is a second mistake, and the block for it names both.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E110 CGP-E113

use cgp::prelude::*;

#[cgp_type]
pub trait HasCredentialType {
    type Credential;
}

#[cgp_auto_getter]
pub trait HasCredential<Context>
where
    Context: HasCredentialType,
{
    fn credential(&self) -> &Context::Credential;
}

#[cgp_component(RequestHandler)]
pub trait CanHandle<Request> {
    fn handle(&self, request: &Request);
}

#[cgp_impl(new HandleWithCredential)]
#[uses(HasCredentialType)]
impl<Request: HasCredential<Self>> RequestHandler<Request> {
    fn handle(&self, request: &Request) {
        let _ = request.credential();
    }
}

#[derive(HasField)]
pub struct Login {
    pub user: String,
}

#[derive(HasField)]
pub struct Logout {
    pub session: u64,
}

pub struct App;

delegate_components! {
    App {
        CredentialTypeProviderComponent: UseType<String>,
        RequestHandlerComponent: HandleWithCredential,
    }
}

pub struct Bare;

delegate_components! {
    Bare {
        RequestHandlerComponent: HandleWithCredential,
    }
}

check_components! {
    App {
        RequestHandlerComponent: Login,
    }
}

check_components! {
    Bare {
        RequestHandlerComponent: Logout,
    }
}

fn main() {}
