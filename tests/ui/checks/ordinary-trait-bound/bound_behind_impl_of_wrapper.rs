//! A bound on a wrapper type whose impl of the trait needs a trait of what the wrapper holds.
//!
//! The provider asks for `Json<Receipt>: IntoResponse`. The impl for `Json<Body>` needs
//! `Body: Serialize`, which `Receipt` does not implement. The message ends at the bound of the
//! provider, although an impl is there for it, and loses rustc's cause, `Receipt: Serialize`.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::prelude::*;

pub trait Serialize {
    fn serialize(&self) -> String;
}

pub trait IntoResponse {
    fn into_response(self) -> String;
}

pub struct Json<Body>(pub Body);

impl<Body: Serialize> IntoResponse for Json<Body> {
    fn into_response(self) -> String {
        self.0.serialize()
    }
}

#[cgp_component(RequestHandler)]
pub trait CanHandle {
    fn handle(&self) -> String;
}

#[cgp_impl(new RespondWith<Body>)]
impl<Body: Default> RequestHandler
where
    Json<Body>: IntoResponse,
{
    fn handle(&self) -> String {
        Json(Body::default()).into_response()
    }
}

#[derive(Default)]
pub struct Receipt;

pub struct App;

delegate_components! {
    App {
        RequestHandlerComponent: RespondWith<Receipt>,
    }
}

check_components! {
    App {
        RequestHandlerComponent,
    }
}

fn main() {}
