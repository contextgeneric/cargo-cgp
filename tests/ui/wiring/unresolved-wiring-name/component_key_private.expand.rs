#![feature(prelude_import)]
//! The component of a dependency whose provider trait is public and whose key is not.
//!
//! `cgp_test_component_library` re-exports `Sealer` from a private module without its key, so no
//! path imports `SealerComponent`. The tool finds the component and no import for it. The provider
//! header and the wiring key therefore keep rustc's `E0425`, and the segment of a path reads as a
//! type that is not declared.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library::Sealer;
impl<__Context__> Sealer<__Context__> for SealByWax {
    fn seal(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<SealerComponent, __Context__, ()> for SealByWax {}
///Provider `SealByWax` for [`Sealer`].
pub struct SealByWax;
pub struct App;
impl DelegateComponent<SealerComponent> for App {
    type Delegate = SealByWax;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SealerComponent, __Context__, __Params__> for App
where
    SealByWax: IsProviderFor<SealerComponent, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<Symbol!("app"), PathCons<SealerComponent, __Wildcard__>>>
for App {
    type Delegate = SealByWax;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<Symbol!("app"), PathCons<SealerComponent, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    SealByWax: IsProviderFor<
        PathCons<Symbol!("app"), PathCons<SealerComponent, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
fn main() {}
