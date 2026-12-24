//! A `#[cgp_impl]` header naming the consumer trait, beside a missing field that the provider
//! borrows.
//!
//! The program makes two mistakes. `impl CanConnect` should be `impl Connector`, and `App` lacks
//! the field `config`. The provider reads the field as `&Config`, so its impl requires that type.
//! The tool reports the header as `[CGP-E032]` and reads the requirements off the impl as written.
//! The `help` on the missing field therefore names the type too, as `config: Config`.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

pub struct Config {
    pub url: String,
}

#[cgp_component(Connector)]
pub trait CanConnect {
    fn connect(&self) -> String;
}

#[cgp_impl(new ConnectByUrl)]
impl CanConnect {
    fn connect(&self, #[implicit] config: &Config) -> String {
        config.url.clone()
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        ConnectorComponent: ConnectByUrl,
    }
}

check_components! {
    App {
        ConnectorComponent,
    }
}

fn main() {}
