//! An impl for a wrapper type with two needs that are not met: a trait and an associated type.
//!
//! The provider asks for `Rows<IntoIter<u16>, Receipt>: IntoResponse`. The impl for
//! `Rows<Items, Footer>` needs an iterator over `u8`, where the program has one over `u16`, and
//! `Footer: Serialize`, which `Receipt` does not implement. rustc names the first one alone. The
//! message names both, since each needs a fix of its own.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E104 CGP-E116 CGP-E117

use std::vec::IntoIter;

use cgp::prelude::*;

pub trait Serialize {
    fn serialize(&self) -> String;
}

pub trait IntoResponse {
    fn into_response(self) -> String;
}

pub struct Rows<Items, Footer> {
    pub items: Items,
    pub footer: Footer,
}

impl<Items, Footer> IntoResponse for Rows<Items, Footer>
where
    Items: Iterator<Item = u8>,
    Footer: Serialize,
{
    fn into_response(self) -> String {
        let total: u32 = self.items.map(u32::from).sum();
        format!("{total} {}", self.footer.serialize())
    }
}

#[cgp_component(RequestHandler)]
pub trait CanHandle<Request> {
    fn handle(&self, request: Request) -> String;
}

#[cgp_impl(new RespondWithRequest)]
impl<Request: IntoResponse> RequestHandler<Request> {
    fn handle(&self, request: Request) -> String {
        request.into_response()
    }
}

pub struct Receipt;

pub struct App;

delegate_components! {
    App {
        RequestHandlerComponent: RespondWithRequest,
    }
}

check_components! {
    App {
        RequestHandlerComponent: Rows<IntoIter<u16>, Receipt>,
    }
}

fn main() {}
