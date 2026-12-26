//! Providers whose impls lack `#[cgp_provider]`, wired on a context that does not meet the needs of
//! two of them.
//!
//! Each impl is `[CGP-E039]`. `App` has no field `name` for `GreetByName`, and `String` is not
//! `Copy` for `RunCopied`. The checks of both fail with the macro too, for these reasons. The tool
//! drops them as consequences of the missing macro, so nothing names the two mistakes until the
//! impls are fixed.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: hidden
//@codes: CGP-E039

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Runner)]
pub trait CanRun {
    fn run(&self);
}

#[cgp_component(Stopper)]
pub trait CanStop {
    fn stop(&self);
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

pub struct GreetByName;

impl<Context: HasName> Greeter<Context> for GreetByName {
    fn greet(context: &Context) {
        println!("{}", context.name());
    }
}

pub struct RunCopied<Speed>(pub Speed);

impl<Context, Speed: Copy> Runner<Context> for RunCopied<Speed> {
    fn run(_context: &Context) {}
}

pub struct StopQuietly;

impl<Context> Stopper<Context> for StopQuietly {
    fn stop(_context: &Context) {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetByName,
        RunnerComponent: RunCopied<String>,
        StopperComponent: StopQuietly,
    }
}

check_components! {
    App {
        GreeterComponent,
        RunnerComponent,
        StopperComponent,
    }
}

fn main() {}
