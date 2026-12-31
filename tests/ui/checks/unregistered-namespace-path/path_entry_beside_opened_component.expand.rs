#![feature(prelude_import)]
//! An entry at a registered path, on a context that joins no namespace and opens another
//! registered component.
//!
//! `ErrorTypeProviderComponent` registers a path in `DefaultNamespace`, which `App` does not join,
//! so no lookup reaches its entry there. Joining the namespace is no fix here:
//! `ErrorRaiserComponent` registers a path too, so the join would conflict with the `open`
//! statement, which wires the component by its key. The help therefore names the missing entry
//! alone.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
pub struct App;
impl DelegateComponent<ErrorRaiserComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@ErrorRaiserComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@ErrorRaiserComponent),
    >: IsProviderFor<ErrorRaiserComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>>
for App {
    type Delegate = RaiseFrom;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    RaiseFrom: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<
                Symbol!("error"),
                PathCons<ErrorTypeProviderComponent, __Wildcard__>,
            >,
        >,
    >,
> for App {
    type Delegate = UseType<String>;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<
                Symbol!("error"),
                PathCons<ErrorTypeProviderComponent, __Wildcard__>,
            >,
        >,
    >,
    __Context__,
    __Params__,
> for App
where
    UseType<
        String,
    >: IsProviderFor<
        PathCons<
            Symbol!("cgp"),
            PathCons<
                Symbol!("core"),
                PathCons<
                    Symbol!("error"),
                    PathCons<ErrorTypeProviderComponent, __Wildcard__>,
                >,
            >,
        >,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<ErrorTypeProviderComponent, ()> for App {}
fn main() {}
