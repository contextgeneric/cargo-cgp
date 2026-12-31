#![feature(prelude_import)]
//! The three mistakes of a `#[handle_error]` body in providers that a context wires, checks, and
//! calls.
//!
//! The context wires every error component. Each provider gets the one report of its mistake, and
//! the checks and the calls add none.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::extra::error::{DebugError, DiscardDetail};
use cgp::prelude::*;
pub trait CanParsePort<Mode>: HasErrorType {
    fn parse_port(
        &self,
        mode: Mode,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__, Mode> CanParsePort<Mode> for __Context__
where
    __Context__: HasErrorType,
    __Context__: PortParser<__Context__, Mode>,
{
    fn parse_port(
        &self,
        mode: Mode,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        <__Context__ as PortParser<__Context__, Mode>>::parse_port(self, mode, raw)
    }
}
///Provider trait for [`CanParsePort`]. A provider imports this trait's component key, [`PortParserComponent`], beside it.
pub trait PortParser<
    __Context__,
    Mode,
>: IsProviderFor<PortParserComponent, __Context__, (Mode)>
where
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        mode: Mode,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error>;
}
impl<__Provider__, __Context__, Mode> PortParser<__Context__, Mode> for __Provider__
where
    __Context__: HasErrorType,
    __Provider__: DelegateComponent<PortParserComponent>
        + IsProviderFor<PortParserComponent, __Context__, (Mode)>,
    <__Provider__ as DelegateComponent<
        PortParserComponent,
    >>::Delegate: PortParser<__Context__, Mode>,
{
    fn parse_port(
        __context__: &__Context__,
        mode: Mode,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Provider__ as DelegateComponent<
            PortParserComponent,
        >>::Delegate as PortParser<
            __Context__,
            Mode,
        >>::parse_port(__context__, mode, raw)
    }
}
///Component marker for [`CanParsePort`].
pub struct PortParserComponent;
impl<__Context__, Mode> PortParser<__Context__, Mode> for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanParsePort<Mode>,
{
    fn parse_port(
        __context__: &__Context__,
        mode: Mode,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <__Context__ as CanParsePort<Mode>>::parse_port(__context__, mode, raw)
    }
}
impl<__Context__, Mode> IsProviderFor<PortParserComponent, __Context__, (Mode)>
for UseContext
where
    __Context__: HasErrorType,
    __Context__: CanParsePort<Mode>,
{}
impl<__Context__, Mode, __Components__, __Path__> PortParser<__Context__, Mode>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Path__: ConcatPath<Path!(@Mode)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Mode)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Mode)>>::Output,
    >>::Delegate: PortParser<__Context__, Mode>,
{
    fn parse_port(
        __context__: &__Context__,
        mode: Mode,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Mode)>>::Output,
        >>::Delegate as PortParser<
            __Context__,
            Mode,
        >>::parse_port(__context__, mode, raw)
    }
}
impl<
    __Context__,
    Mode,
    __Components__,
    __Path__,
> IsProviderFor<PortParserComponent, __Context__, (Mode)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasErrorType,
    __Path__: ConcatPath<Path!(@Mode)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Mode)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Mode)>>::Output,
    >>::Delegate: IsProviderFor<PortParserComponent, __Context__, (Mode)>
        + PortParser<__Context__, Mode>,
{}
pub struct Ask;
pub struct Raise;
pub struct Wrap;
impl<__Context__> PortParser<__Context__, Ask> for AskPort
where
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        _mode: Ask,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, (Ask)> for AskPort
where
    __Context__: HasErrorType,
{}
///Provider `AskPort` for [`PortParser`].
pub struct AskPort;
impl<__Context__> PortParser<__Context__, Raise> for RaisePort
where
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        _mode: Raise,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <__Context__ as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                        __error__,
                    ),
                )
            }
        }
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, (Raise)> for RaisePort
where
    __Context__: HasErrorType,
{}
///Provider `RaisePort` for [`PortParser`].
pub struct RaisePort;
impl<__Context__> PortParser<__Context__, Wrap> for WrapPort
where
    __Context__: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    __Context__: HasErrorType,
{
    fn parse_port(
        __context__: &__Context__,
        _mode: Wrap,
        raw: &str,
    ) -> Result<u16, <__Context__ as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <__Context__ as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                        __error__,
                        FormattedArguments::new(format_args!("port")),
                    ),
                )
            }
        }
    }
}
impl<__Context__> IsProviderFor<PortParserComponent, __Context__, (Wrap)> for WrapPort
where
    __Context__: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    __Context__: HasErrorType,
{}
///Provider `WrapPort` for [`PortParser`].
pub struct WrapPort;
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
impl DelegateComponent<PortParserComponent> for App {
    type Delegate = RedirectLookup<App, Path!(@PortParserComponent)>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<PortParserComponent, __Context__, __Params__> for App
where
    RedirectLookup<
        App,
        Path!(@PortParserComponent),
    >: IsProviderFor<PortParserComponent, __Context__, __Params__>,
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
impl DelegateComponent<ErrorWrapperWithContextComponent> for App {
    type Delegate = WrapErrorWithoutContext;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorWrapperWithContextComponent, __Context__, __Params__> for App
where
    WrapErrorWithoutContext: IsProviderFor<
        ErrorWrapperWithContextComponent,
        __Context__,
        __Params__,
    >,
{}
impl DelegateComponent<ErrorWrapperComponent> for App {
    type Delegate = DiscardDetail;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ErrorWrapperComponent, __Context__, __Params__> for App
where
    DiscardDetail: IsProviderFor<ErrorWrapperComponent, __Context__, __Params__>,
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
    type Delegate = cgp::extra::error::RaiseFrom;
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
    cgp::extra::error::RaiseFrom: IsProviderFor<
        PathCons<ErrorRaiserComponent, PathCons<String, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<PortParserComponent, PathCons<Ask, __Wildcard__>>> for App {
    type Delegate = AskPort;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<PortParserComponent, PathCons<Ask, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    AskPort: IsProviderFor<
        PathCons<PortParserComponent, PathCons<Ask, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<PortParserComponent, PathCons<Raise, __Wildcard__>>>
for App {
    type Delegate = RaisePort;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<PortParserComponent, PathCons<Raise, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    RaisePort: IsProviderFor<
        PathCons<PortParserComponent, PathCons<Raise, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
impl<
    __Wildcard__,
> DelegateComponent<PathCons<PortParserComponent, PathCons<Wrap, __Wildcard__>>>
for App {
    type Delegate = WrapPort;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<PortParserComponent, PathCons<Wrap, __Wildcard__>>,
    __Context__,
    __Params__,
> for App
where
    WrapPort: IsProviderFor<
        PathCons<PortParserComponent, PathCons<Wrap, __Wildcard__>>,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<PortParserComponent, Ask> for App {}
impl __CheckApp<PortParserComponent, Raise> for App {}
impl __CheckApp<PortParserComponent, Wrap> for App {}
fn main() {
    let _ = App.parse_port(Ask, "80");
    let _ = App.parse_port(Raise, "80");
    let _ = App.parse_port(Wrap, "80");
}
