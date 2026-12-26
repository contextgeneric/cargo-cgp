#![feature(prelude_import)]
//! Two conflicts that one macro call of the program writes at one place.
//!
//! The call wires each of two paths twice. rustc gives an `E0119` for each, whose message cuts both
//! paths short and names `Tower` as the type. Nothing tells which of the two an error is about, so
//! the tool words both as the first, and drops the second as a repeat. The conflict of `@app.two`
//! shows once the other is fixed.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct GreetHello;
pub struct Tower;
macro_rules! wire_paths {
    ($($name:ident)*) => {
        delegate_components! { Tower { $(@ app.$name : GreetHello,)* } }
    };
}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("one"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>>
for Tower {
    type Delegate = GreetHello;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
    __Context__,
    __Params__,
> for Tower
where
    GreetHello: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Symbol!("two"), __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
