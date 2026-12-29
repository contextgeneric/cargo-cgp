//! A field that the context lacks, behind two impls for types that hold the context.
//!
//! The provider asks for `Json<Page<App>>: IntoResponse`. The impl for `Json<Body>` needs
//! `Body: Serialize`, and the one for `Page<App>` needs the getter `HasTitle` of `App`, which lacks
//! the field `title`. The message ends at the bound of the provider, and does not name the field.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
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

#[cgp_auto_getter]
pub trait HasTitle {
    fn title(&self) -> &str;
}

pub struct Page<Context>(pub Context);

impl<Context: HasTitle> Serialize for Page<Context> {
    fn serialize(&self) -> String {
        self.0.title().to_owned()
    }
}

#[cgp_component(RequestHandler)]
pub trait CanHandle {
    fn handle(&self) -> String;
}

#[cgp_impl(new RespondWithPage)]
impl RequestHandler
where
    Self: Clone,
    Json<Page<Self>>: IntoResponse,
{
    fn handle(&self) -> String {
        Json(Page(self.clone())).into_response()
    }
}

#[derive(Clone, HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        RequestHandlerComponent: RespondWithPage,
    }
}

check_components! {
    App {
        RequestHandlerComponent,
    }
}

fn main() {}
