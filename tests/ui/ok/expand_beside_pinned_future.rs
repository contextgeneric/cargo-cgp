//! A provider that pins a future with `pin!`, beside CGP code that has nothing to do with it.
//!
//! `pin!` expands to `super let`, which the parser of `cargo cgp expand` does not know. Only the
//! body that holds it may stay as the compiler prints it. The header of its method, the other
//! provider in the module, and the fields of `App` read in CGP's own notation.

use core::future::Future;
use core::pin::pin;

use cgp::prelude::*;

#[cgp_component(Fetcher)]
#[async_trait]
pub trait CanFetch {
    async fn fetch(&self) -> u32;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub async fn wait_for(future: core::pin::Pin<&mut impl Future<Output = u32>>) -> u32 {
    future.await
}

pub mod providers {
    use super::*;

    #[cgp_impl(new FetchPinned)]
    impl Fetcher {
        async fn fetch(&self, #[implicit] count: u32) -> u32 {
            let future = pin!(async move { count });
            wait_for(future).await
        }
    }

    #[cgp_impl(new GreetByName)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hello, {name}!")
        }
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub count: u32,
}

delegate_and_check_components! {
    App {
        FetcherComponent: providers::FetchPinned,
        GreeterComponent: providers::GreetByName,
    }
}

fn main() {}
