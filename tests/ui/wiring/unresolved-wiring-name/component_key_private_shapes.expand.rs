#![feature(prelude_import)]
//! The private key of a dependency's component, reached by each other form of a header and by
//! entries.
//!
//! No path imports `SealerComponent`, so each error says that the component is private: on the
//! headers that name the trait through its crate, on the entries that `wire_sealer!` writes, once
//! for both, and on the header of `Marker`. That one renames the trait and derives another name,
//! but an attribute that names the key would not resolve either. Of `StamperComponent`, the
//! dependency exports the consumer trait alone, which the help then names.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_component_library as library;
use cgp_test_component_library::{Sealer as Marker, StampNothing};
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
impl<__Context__> Marker<__Context__> for SealByMark {
    fn seal(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<MarkerComponent, __Context__, ()> for SealByMark {}
///Provider `SealByMark` for [`Marker`].
pub struct SealByMark;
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
pub struct Envelope;
impl DelegateComponent<StamperComponent> for Envelope {
    type Delegate = StampNothing;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<StamperComponent, __Context__, __Params__> for Envelope
where
    StampNothing: IsProviderFor<StamperComponent, __Context__, __Params__>,
{}
fn main() {}
