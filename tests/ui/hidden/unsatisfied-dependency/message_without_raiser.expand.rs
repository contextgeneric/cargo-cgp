#![feature(prelude_import)]
//! A `#[handle_error]` function whose `raise_error!` message the context's raiser does not cover.
//!
//! The tool recovers the missing raiser entry that rustc's `E0599` hides, as
//! ``[CGP-E003] missing wiring for `@ErrorRaiserComponent.FormattedArguments<'_>` on `App` ``.
//! `parse_port` has a receiver, so `raise_error!` raises a `FormattedArguments<'_>` through
//! `CanRaiseErrorWithContext`, which `App` forwards to its own `CanRaiseError` with
//! `RaiseErrorWithoutContext`. `App` opens that raiser with entries for `ParseIntError` and
//! `String` alone. Calling the method fails with rustc's "the method exists but its trait bounds
//! were not satisfied", whose note names the `RedirectLookup` bound, and the call-site anchor walks
//! `App: ParsePort` through the forwarding provider and the redirect to the missing path entry.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::extra::error::{DebugError, RaiseFrom};
use cgp::prelude::*;
///The trait for the `parse_port` operation.
pub trait ParsePort: HasErrorType {
    ///The `parse_port` operation.
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePort for __Context__
where
    Self: CanRaiseErrorWithContext<ParseIntError>
        + for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        if raw.is_empty() {
            return Err(
                <Self as CanRaiseErrorWithContext<
                    _,
                >>::raise_error_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    FormattedArguments::new(format_args!("no port given")),
                ),
            );
        }
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                )
            }
        }
    }
}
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
impl DelegateComponent<ErrorTypeProviderComponent> for App {
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<String>: IsProviderFor<ErrorTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<ErrorRaiserWithContextComponent> for App {
    type Delegate = RaiseErrorWithoutContext;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorRaiserWithContextComponent, __Context__, __Params__> for App
where
    RaiseErrorWithoutContext: IsProviderFor<
        ErrorRaiserWithContextComponent,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<ErrorRaiserComponent, PathCons<ParseIntError, __Wildcard__>>,
> for App {
    type Delegate = DebugError;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<ErrorRaiserComponent, PathCons<ParseIntError, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    DebugError: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<ParseIntError, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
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
fn main() {
    let _ = App.parse_port("80");
}
