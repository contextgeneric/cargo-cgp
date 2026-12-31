#![feature(prelude_import)]
//! `delegate_and_check_components!` with a generic key, `<I> FooKeyComponent<I>: AnyFoo`.
//!
//! Without `#[check_params(I)]` the derived check tests the key at unit parameters, which `AnyFoo`
//! does not provide, so rustc reports `AnyFoo: IsProviderFor<FooKeyComponent<I>, App>` and
//! suggests a `where` clause spliced into the entry. The tool reports `[CGP-E060]`, the check
//! naming no parameters, with `#[check_params(I)]` in the help; the generated `__CanUseApp` check
//! impl is not read as a wrapper trait the programmer wrote.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
use cgp::prelude::*;
pub trait CanFoo<I> {
    fn foo(&self, tag: PhantomData<I>) -> u8;
}
impl<__Context__, I> CanFoo<I> for __Context__
where
    __Context__: FooProvider<__Context__, I>,
{
    fn foo(&self, tag: PhantomData<I>) -> u8 {
        <__Context__ as FooProvider<__Context__, I>>::foo(self, tag)
    }
}
///Provider trait for [`CanFoo`]. A provider imports this trait's component key, [`FooKeyComponent`], beside it.
pub trait FooProvider<
    __Context__,
    I,
>: IsProviderFor<FooKeyComponent<I>, __Context__, (I)> {
    fn foo(__context__: &__Context__, tag: PhantomData<I>) -> u8;
}
impl<__Provider__, __Context__, I> FooProvider<__Context__, I> for __Provider__
where
    __Provider__: DelegateComponent<FooKeyComponent<I>>
        + IsProviderFor<FooKeyComponent<I>, __Context__, (I)>,
    <__Provider__ as DelegateComponent<
        FooKeyComponent<I>,
    >>::Delegate: FooProvider<__Context__, I>,
{
    fn foo(__context__: &__Context__, tag: PhantomData<I>) -> u8 {
        <<__Provider__ as DelegateComponent<
            FooKeyComponent<I>,
        >>::Delegate as FooProvider<__Context__, I>>::foo(__context__, tag)
    }
}
///Component marker for [`CanFoo`].
pub struct FooKeyComponent<I>(pub ::core::marker::PhantomData<I>);
impl<__Context__, I> FooProvider<__Context__, I> for UseContext
where
    __Context__: CanFoo<I>,
{
    fn foo(__context__: &__Context__, tag: PhantomData<I>) -> u8 {
        <__Context__ as CanFoo<I>>::foo(__context__, tag)
    }
}
impl<__Context__, I> IsProviderFor<FooKeyComponent<I>, __Context__, (I)> for UseContext
where
    __Context__: CanFoo<I>,
{}
impl<__Context__, I, __Components__, __Path__> FooProvider<__Context__, I>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@I)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@I)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@I)>>::Output,
    >>::Delegate: FooProvider<__Context__, I>,
{
    fn foo(__context__: &__Context__, tag: PhantomData<I>) -> u8 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@I)>>::Output,
        >>::Delegate as FooProvider<__Context__, I>>::foo(__context__, tag)
    }
}
impl<
    __Context__,
    I,
    __Components__,
    __Path__,
> IsProviderFor<FooKeyComponent<I>, __Context__, (I)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@I)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@I)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@I)>>::Output,
    >>::Delegate: IsProviderFor<FooKeyComponent<I>, __Context__, (I)>
        + FooProvider<__Context__, I>,
{}
impl<__Context__, I> FooProvider<__Context__, I> for AnyFoo {
    fn foo(__context__: &__Context__, _tag: PhantomData<I>) -> u8 {
        0
    }
}
impl<__Context__, I> IsProviderFor<FooKeyComponent<I>, __Context__, (I)> for AnyFoo {}
///Provider `AnyFoo` for [`FooProvider`].
pub struct AnyFoo;
pub struct App;
impl<I> DelegateComponent<FooKeyComponent<I>> for App {
    type Delegate = AnyFoo;
}
impl<
    I,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<FooKeyComponent<I>, __Context__, __Params__> for App
where
    AnyFoo: IsProviderFor<FooKeyComponent<I>, __Context__, __Params__>,
{}
trait __CanUseApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<I> __CanUseApp<FooKeyComponent<I>, ()> for App {}
fn main() {}
