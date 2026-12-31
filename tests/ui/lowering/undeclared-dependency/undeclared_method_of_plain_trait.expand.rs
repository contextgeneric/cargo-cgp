#![feature(prelude_import)]
//! Bodies that call methods of traits that are not CGP's on the context, without declaring them.
//!
//! `ToString`, `Default`, and the program's own `Weigh` are ordinary traits. `#[uses]` could
//! declare each of them, but the tool looks for the called method among CGP traits alone. So it
//! leaves rustc's `E0599`, which names the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> u64;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u64 {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u64;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u64 {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> u64 {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u64 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
///The trait for the `shown` operation.
pub trait Shown {
    ///The `shown` operation.
    fn shown(&self) -> String;
}
impl<__Context__> Shown for __Context__ {
    fn shown(&self) -> String {
        self.to_string()
    }
}
impl<__Context__> Greeter<__Context__> for GreetDefault {
    fn greet(__context__: &__Context__) -> u64 {
        let _ = __Context__::default();
        0
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetDefault {}
///Provider `GreetDefault` for [`Greeter`].
pub struct GreetDefault;
pub trait Weigh {
    fn weigh(&self) -> u64;
}
impl<__Context__> Greeter<__Context__> for GreetWeight {
    fn greet(__context__: &__Context__) -> u64 {
        __context__.weigh()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetWeight {}
///Provider `GreetWeight` for [`Greeter`].
pub struct GreetWeight;
fn main() {}
