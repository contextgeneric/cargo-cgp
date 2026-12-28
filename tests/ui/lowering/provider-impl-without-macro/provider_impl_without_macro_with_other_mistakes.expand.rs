#![feature(prelude_import)]
//! Providers whose impls lack `#[cgp_provider]`, wired on a context that does not meet the needs of
//! two of them.
//!
//! Each impl is `[CGP-E039]`. `App` has no field `name` for `GreetByName`, and `String` is not
//! `Copy` for `RunCopied`. These two mistakes stay once the impls are fixed, so each has a report
//! of its own. The check of `StopQuietly` fails for the missing macro alone, and the tool drops it.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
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
    fn greet(__context__: &__Context__) {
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
    fn greet(__context__: &__Context__) {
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
pub trait CanRun {
    fn run(&self);
}
impl<__Context__> CanRun for __Context__
where
    __Context__: Runner<__Context__>,
{
    fn run(&self) {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
    fn run(__context__: &__Context__);
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RunnerComponent>
        + IsProviderFor<RunnerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<RunnerComponent>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
///Component marker for [`CanRun`].
pub struct RunnerComponent;
impl<__Context__> Runner<__Context__> for UseContext
where
    __Context__: CanRun,
{
    fn run(__context__: &__Context__) {
        <__Context__ as CanRun>::run(__context__)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: CanRun,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
{
    fn run(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Runner<__Context__>>::run(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RunnerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
pub trait CanStop {
    fn stop(&self);
}
impl<__Context__> CanStop for __Context__
where
    __Context__: Stopper<__Context__>,
{
    fn stop(&self) {
        <__Context__ as Stopper<__Context__>>::stop(self)
    }
}
///Provider trait for [`CanStop`]. A provider imports this trait's component key, [`StopperComponent`], beside it.
pub trait Stopper<__Context__>: IsProviderFor<StopperComponent, __Context__, ()> {
    fn stop(__context__: &__Context__);
}
impl<__Provider__, __Context__> Stopper<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<StopperComponent>
        + IsProviderFor<StopperComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        StopperComponent,
    >>::Delegate: Stopper<__Context__>,
{
    fn stop(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            StopperComponent,
        >>::Delegate as Stopper<__Context__>>::stop(__context__)
    }
}
///Component marker for [`CanStop`].
pub struct StopperComponent;
impl<__Context__> Stopper<__Context__> for UseContext
where
    __Context__: CanStop,
{
    fn stop(__context__: &__Context__) {
        <__Context__ as CanStop>::stop(__context__)
    }
}
impl<__Context__> IsProviderFor<StopperComponent, __Context__, ()> for UseContext
where
    __Context__: CanStop,
{}
impl<__Context__, __Components__, __Path__> Stopper<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Stopper<__Context__>,
{
    fn stop(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Stopper<__Context__>>::stop(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<StopperComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<StopperComponent, __Context__, ()>
        + Stopper<__Context__>,
{}
pub trait HasName {
    fn name(&self) -> &str;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub struct GreetByName;
impl<Context: HasName> Greeter<Context> for GreetByName {
    fn greet(context: &Context) {
        {
            ::std::io::_print(format_args!("{0}\n", context.name()));
        };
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
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetByName;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetByName: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<RunnerComponent> for App {
    type Delegate = RunCopied<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RunnerComponent, __Context__, __Params__> for App
where
    RunCopied<String>: IsProviderFor<RunnerComponent, __Context__, __Params__>,
{}
impl DelegateComponent<StopperComponent> for App {
    type Delegate = StopQuietly;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<StopperComponent, __Context__, __Params__> for App
where
    StopQuietly: IsProviderFor<StopperComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
impl __CheckApp<RunnerComponent, ()> for App {}
impl __CheckApp<StopperComponent, ()> for App {}
fn main() {}
