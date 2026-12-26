#![feature(prelude_import)]
//! The private key of a dependency's component, reached by each other form of a header and by a
//! macro.
//!
//! No path imports `SealerComponent`. A header that names the trait through its crate keeps rustc's
//! `E0425`, and so do the entries that `wire_sealer!` writes. `Stamper` renames the trait, so its
//! header derives another name. The message there suggests an attribute with `SealerComponent`,
//! which does not resolve either.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library as library;
use cgp_test_component_library::Sealer as Stamper;
pub struct SealByWax;
impl<__Context__> library::Sealer<__Context__> for SealByWax {
    fn seal(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<library::SealerComponent, __Context__, ()>
for SealByWax {}
impl<Context> cgp_test_component_library::Sealer<Context> for SealByInk {
    fn seal(_context: &Context) {}
}
impl<Context> IsProviderFor<cgp_test_component_library::SealerComponent, Context, ()>
for SealByInk {}
///Provider `SealByInk` for [`Sealer`](cgp_test_component_library::Sealer).
pub struct SealByInk;
impl<__Context__> Stamper<__Context__> for SealByStamp {
    fn seal(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<StamperComponent, __Context__, ()> for SealByStamp {}
///Provider `SealByStamp` for [`Stamper`].
pub struct SealByStamp;
pub struct Letter;
pub struct Parcel;
macro_rules! wire_sealer {
    ($($context:ident)*) => {
        $(delegate_components! { $context { SealerComponent : SealByWax } })*
    };
}
impl DelegateComponent<SealerComponent> for Letter {
    type Delegate = SealByWax;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SealerComponent, __Context__, __Params__> for Letter
where
    SealByWax: IsProviderFor<SealerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<SealerComponent> for Parcel {
    type Delegate = SealByWax;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<SealerComponent, __Context__, __Params__> for Parcel
where
    SealByWax: IsProviderFor<SealerComponent, __Context__, __Params__>,
{}
fn main() {}
