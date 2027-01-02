//! A missing field at the second link of a chain of `#[implicit]` sources.
//!
//! `host` is read from the argument `request`, and `name` from `host`. `WebRequest` has the field
//! `host`, and its type `Host` lacks `name`. The bound of each link is on the type of its own
//! source, so the tool leads with `[CGP-E110]`: the field is missing on `Host`, neither on the
//! request nor on the context `App`, which has a `name`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(HostReader)]
pub trait CanReadHost<Request> {
    fn host_name(&self, request: &Request) -> String;
}

#[cgp_impl(new ReadHostName)]
impl<Request, Host> HostReader<Request>
where
    Request: HasHost<Host = Host>,
{
    fn host_name(
        &self,
        request: &Request,
        #[implicit(in request)] host: &Host,
        #[implicit(in host)] name: &String,
    ) -> String {
        name.clone()
    }
}

pub trait HasHost {
    type Host;
}

#[derive(HasField)]
pub struct Host {
    pub port: u16,
}

#[derive(HasField)]
pub struct WebRequest {
    pub host: Host,
}

impl HasHost for WebRequest {
    type Host = Host;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        HostReaderComponent: ReadHostName,
    }
}

check_components! {
    App {
        HostReaderComponent: WebRequest,
    }
}

fn main() {}
