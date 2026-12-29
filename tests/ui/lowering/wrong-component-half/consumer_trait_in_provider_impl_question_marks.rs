//! A `#[cgp_impl]` header naming the consumer trait, over a body with a wrong `?` of its own.
//!
//! Two rules drop errors here, and each may take only what follows from another mistake. The wrong
//! header gives errors on its trait, at the attribute, and on the method, which `[CGP-E032]` stands
//! for. `App` has no `name` field, so the call of `handle` fails, and rustc then reports the `?`
//! around the call twice, since its type is unknown.
//!
//! The other two errors are mistakes of their own and must show: the `?` on an `Option` inside the
//! argument of the failing call, and the `String` in place of a `u8`. Both stay once the header and
//! the field are fixed.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E103 CGP-E110

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{CanHandle, Handler, HandlerComponent, PipeHandlers};
use cgp::prelude::*;

pub struct Prog<Steps>(pub PhantomData<Steps>);

#[async_trait]
#[cgp_impl(new HandleName)]
#[use_type(HasErrorType.Error)]
impl<Code, Input> Handler<Code, Input> {
    type Output = String;

    async fn handle(
        &self,
        _tag: PhantomData<Code>,
        _input: Input,
        #[implicit] name: &str,
    ) -> Result<String, Error> {
        Ok(name.to_owned())
    }
}

cgp_namespace! {
    new AppNamespace: DefaultNamespace {
        @cgp.core.error.ErrorTypeProviderComponent:
            UseType<String>,

        @cgp.extra.handler.HandlerComponent.<Steps> Prog<Steps>:
            PipeHandlers<Steps>,
    }
}

#[derive(HasField)]
pub struct App {
    pub port: String,
}

delegate_components! {
    App {
        namespace AppNamespace;
    }
}

#[async_trait]
#[cgp_component(Visitor)]
pub trait CanVisit {
    async fn visit(&self, app: &App) -> Result<u8, String>;
}

fn find_input() -> Option<u8> {
    None
}

fn read_count() -> Result<String, String> {
    Err("no count".to_owned())
}

// MISTAKE: `CanVisit` is the consumer trait.
#[async_trait]
#[cgp_impl(new VisitApp)]
impl CanVisit {
    async fn visit(&self, app: &App) -> Result<u8, String> {
        // MISTAKES: `App` has no `name`, and `find_input` gives an `Option`.
        app.handle(PhantomData::<Prog<Product![HandleName]>>, find_input()?)
            .await?;

        // MISTAKE: `read_count` gives a `String`.
        let count: u8 = read_count()?;
        Ok(count)
    }
}

fn main() {}
