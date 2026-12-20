#![feature(prelude_import)]
//! An error backend's aggregate provider wired by path on a context that does not join
//! `DefaultNamespace`.
//!
//! `App` wires `@cgp.core.error: UseBoxedStdError`, the form the skill teaches. A component reaches
//! its registered path only through the namespace, so the entry never serves a lookup. The call to
//! the `#[handle_error]` method `check_code` then fails. The tool reports missing wiring for
//! `ErrorTypeProviderComponent` and `ErrorRaiserWithContextComponent`, while `App`'s table holds an
//! entry whose path covers both. Neither the headline nor the help names
//! `namespace DefaultNamespace;`. One entry of the tree gives the provider of
//! `ErrorRaiserWithContext<FormattedArguments<'_>>` as `_`, which names no provider. The backend
//! comes from the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use cgp_test_error_std::UseBoxedStdError;
///The trait for the `check_code` operation.
pub trait CheckCode: HasErrorType {
    ///The `check_code` operation.
    fn check_code(&self, code: u32) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> CheckCode for __Context__
where
    Self: for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn check_code(&self, code: u32) -> Result<u32, <Self as HasErrorType>::Error> {
        if code == 0 {
            Ok(code)
        } else {
            Err(
                <Self as CanRaiseErrorWithContext<
                    _,
                >>::raise_error_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    FormattedArguments::new(format_args!("code {0}", code)),
                ),
            )
        }
    }
}
pub struct App;
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("cgp"),
        PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
    >,
> for App {
    type Delegate = UseBoxedStdError;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("cgp"),
        PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
    >,
    __Context__,
    __Params__,
> for App
where
    UseBoxedStdError: IsProviderFor<
        PathCons<
            Symbol!("cgp"),
            PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
        >,
        __Context__,
        __Params__,
    >,
{}
fn main() {
    let _ = App.check_code(1);
}
