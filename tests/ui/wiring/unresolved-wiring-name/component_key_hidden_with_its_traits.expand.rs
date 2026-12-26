#![feature(prelude_import)]
//! A key that nothing declares, with the name of a component that a dependency keeps to itself.
//!
//! `cgp_test_component_library` exports neither the traits nor the key of its `CacherComponent`, so
//! the program cannot mean that one. The key and the segment of the path therefore read as names
//! that are not declared, and nothing speaks of the dependency.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub use cgp_test_component_library::StampNothing;
pub struct CacheNothing;
pub struct App;
impl DelegateComponent<CacherComponent> for App {
    type Delegate = CacheNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CacherComponent, __Context__, __Params__> for App
where
    CacheNothing: IsProviderFor<CacherComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<CacherComponent, __Wildcard__>>>
for App {
    type Delegate = CacheNothing;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<CacherComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    CacheNothing: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<CacherComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
