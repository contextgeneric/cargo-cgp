//! `#[check_providers(GreetAndBye)]` over two components whose markers rustc names by their module.
//!
//! `legacy` declares two other types with the same names, so rustc writes the checked markers as
//! `greeting::GreeterComponent` and `greeting::FarewellComponent`. Both errors share the caret on
//! `GreetAndBye`. The tool reads each error's component from its message, in that longer spelling,
//! and gives each its own `[CGP-E002]` block: `Greeter` needs `name`, and `Farewell` needs `title`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E002 CGP-E102 CGP-E110

use cgp::prelude::*;

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_component(Farewell)]
    pub trait CanSayBye {
        fn bye(&self) -> String;
    }
}

pub mod legacy {
    pub struct GreeterComponent;

    pub struct FarewellComponent;
}

#[cgp_impl(new GreetAndBye)]
impl greeting::Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("hello {name}")
    }
}

#[cgp_impl(GreetAndBye)]
impl greeting::Farewell {
    fn bye(&self, #[implicit] title: &str) -> String {
        format!("bye {title}")
    }
}

pub struct App;

check_components! {
    #[check_providers(GreetAndBye)]
    App {
        greeting::GreeterComponent,
        greeting::FarewellComponent,
    }
}

fn main() {}
