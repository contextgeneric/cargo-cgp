#![feature(prelude_import)]
//! `PromoteAsync<Double>` wired as a handler for a hand-written `Computer` provider.
//!
//! The step from a `TryComputer` to a `Handler` is right, and the one before it is missing.
//! `[CGP-E115]` says `Double` does not implement `TryComputer`, and its `help` names the adapter
//! that makes it one, `Promote<Double>`, with the `use` it needs, which the solver confirms.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{Computer, ComputerComponent, HandlerComponent, PromoteAsync};
use cgp::prelude::*;
impl<Context, Code> Computer<Context, Code, u64> for Double {
    type Output = u64;
    fn compute(_context: &Context, _code: PhantomData<Code>, input: u64) -> u64 {
        input * 2
    }
}
impl<Context, Code> IsProviderFor<ComputerComponent, Context, (Code, u64)> for Double {}
///Provider `Double` for [`Computer`].
pub struct Double;
pub struct App;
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
impl DelegateComponent<HandlerComponent> for App {
    type Delegate = PromoteAsync<Double>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HandlerComponent, __Context__, __Params__> for App
where
    PromoteAsync<Double>: IsProviderFor<HandlerComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<HandlerComponent, ((), u64)> for App {}
fn main() {}
