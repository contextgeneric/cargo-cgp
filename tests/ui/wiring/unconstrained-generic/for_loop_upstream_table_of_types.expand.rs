#![feature(prelude_import)]
//! A `for` loop over a namespace of another crate that has an entry for a type alone.
//!
//! The tool knows a namespace by an entry for a component or a path, which `TextNamespace` lacks.
//! The mistake is reported as the `[CGP-E019]` of an entry, whose help says to remove the loop's
//! variables.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_crate_a::TextNamespace;
pub struct Greeting;
pub struct App;
impl<
    __Wildcard__,
    T,
    Provider,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<Greeting, __Wildcard__>>> for App
where
    T: TextNamespace<App, Delegate = Provider>,
{
    type Delegate = Provider;
}
impl<
    __Wildcard__,
    T,
    Provider,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<Greeting, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    T: TextNamespace<App, Delegate = Provider>,
    Provider: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<Greeting, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
