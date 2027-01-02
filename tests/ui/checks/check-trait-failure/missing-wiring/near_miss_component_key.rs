//! A context that wires a component whose name differs from the missing one's in its case alone.
//!
//! `App` wires `HTTPClientComponent`, the key of `CanSendHTTP`. Its check asks for
//! `HttpClientComponent`, the key of `CanSendHttp`. The tool reports the missing component. A help
//! names the similar key, before the one that wires the component.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::prelude::*;

#[cgp_component(HttpClient)]
pub trait CanSendHttp {
    fn send_http(&self, url: &str) -> String;
}

#[cgp_component(HTTPClient)]
pub trait CanSendHTTP {
    fn send_legacy(&self, url: &str) -> String;
}

#[cgp_impl(new EchoUrl)]
impl HTTPClient {
    fn send_legacy(&self, url: &str) -> String {
        url.to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        HTTPClientComponent: EchoUrl,
    }
}

check_components! {
    App {
        HttpClientComponent,
    }
}

fn main() {}
