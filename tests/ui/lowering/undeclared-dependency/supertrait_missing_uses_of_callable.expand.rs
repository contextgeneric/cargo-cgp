#![feature(prelude_import)]
//! A component that requires `HasName` and `Fn(&u8) -> u8` of the context, neither of them
//! declared.
//!
//! The `[CGP-E036]` writes the second as `Fn<(&u8,)>`, the form that the compiler has for it. An
//! attribute cannot hold that form, so the tool gives no help, also none for `HasName` alone. The
//! fix is `#[uses(HasName, Fn(&u8) -> u8)]`. rustc's own error on the requirement stays beside the
//! report.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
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
pub trait CanRun: HasName + Fn(&u8) -> u8 {
    fn run(&self);
}
impl<__Context__> CanRun for __Context__
where
    __Context__: HasName + Fn(&u8) -> u8,
    __Context__: Runner<__Context__>,
{
    fn run(&self) {
        <__Context__ as Runner<__Context__>>::run(self)
    }
}
///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()>
where
    __Context__: HasName + Fn(&u8) -> u8,
{
    fn run(__context__: &__Context__);
}
impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
where
    __Context__: HasName + Fn(&u8) -> u8,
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
    __Context__: HasName + Fn(&u8) -> u8,
    __Context__: CanRun,
{
    fn run(__context__: &__Context__) {
        <__Context__ as CanRun>::run(__context__)
    }
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
where
    __Context__: HasName + Fn(&u8) -> u8,
    __Context__: CanRun,
{}
impl<__Context__, __Components__, __Path__> Runner<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasName + Fn(&u8) -> u8,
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
    __Context__: HasName + Fn(&u8) -> u8,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()> + Runner<__Context__>,
{}
impl<__Context__> Runner<__Context__> for RunNothing {
    fn run(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for RunNothing {}
///Provider `RunNothing` for [`Runner`].
pub struct RunNothing;
fn main() {}
