//! A dyn type of a `#[derive_dyn]` component with an `async fn` under CGP's `#[async_trait]`.
//!
//! `#[async_trait]` below `#[cgp_component]` only allows a lint, so the trait that `#[derive_dyn]`
//! writes has an `async fn` too. Such a method is not dyn compatible, so the field's
//! `Box<dyn DynFetcher<App>>` fails with `E0038`. The attribute of the same name in the
//! `async-trait` crate boxes each future, and gives a dyn-compatible trait instead.
//!
//! `#[derive(HasField)]` names the field's type too, so rustc repeats the error there, and twice at
//! the field, once with a suggestion to write `Self`. The tool keeps one copy per place and drops
//! that suggestion, which does not apply.
//!
//! CGP error class: dyn-incompatible generated trait (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/dyn-incompatible-trait.md).

//@quality: acceptable
//@codes: none

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Fetcher)]
#[derive_dyn]
#[async_trait]
pub trait CanFetch {
    async fn fetch(&self, key: &str) -> String;
}

#[derive(HasField)]
pub struct App {
    pub fetcher: Box<dyn DynFetcher<App>>,
}

delegate_components! {
    App {
        FetcherComponent: UseDyn<Symbol!("fetcher")>,
    }
}

fn main() {}
