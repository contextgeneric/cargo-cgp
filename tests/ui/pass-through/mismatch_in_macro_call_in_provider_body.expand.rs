#![feature(prelude_import)]
//! The body of a `#[cgp_impl]` passes a call on `self` to `vec!`, where another type belongs. The
//! `E0308` must be on the `self` of the call, and must not reach from the attribute to it. The
//! macro rebuilds the tokens of a macro's call, so each group of them has to keep its own place.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasName {
    fn name(&self, size: usize) -> String;
}
pub trait CanListSizes {
    fn sizes(&self) -> Vec<u8>;
}
impl<__Context__> CanListSizes for __Context__
where
    __Context__: SizeLister<__Context__>,
{
    fn sizes(&self) -> Vec<u8> {
        <__Context__ as SizeLister<__Context__>>::sizes(self)
    }
}
///Provider trait for [`CanListSizes`]. A provider imports this trait's component key, [`SizeListerComponent`], beside it.
pub trait SizeLister<__Context__>: IsProviderFor<SizeListerComponent, __Context__, ()> {
    fn sizes(__context__: &__Context__) -> Vec<u8>;
}
impl<__Provider__, __Context__> SizeLister<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<SizeListerComponent>
        + IsProviderFor<SizeListerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        SizeListerComponent,
    >>::Delegate: SizeLister<__Context__>,
{
    fn sizes(__context__: &__Context__) -> Vec<u8> {
        <<__Provider__ as DelegateComponent<
            SizeListerComponent,
        >>::Delegate as SizeLister<__Context__>>::sizes(__context__)
    }
}
///Component marker for [`CanListSizes`].
pub struct SizeListerComponent;
impl<__Context__> SizeLister<__Context__> for UseContext
where
    __Context__: CanListSizes,
{
    fn sizes(__context__: &__Context__) -> Vec<u8> {
        <__Context__ as CanListSizes>::sizes(__context__)
    }
}
impl<__Context__> IsProviderFor<SizeListerComponent, __Context__, ()> for UseContext
where
    __Context__: CanListSizes,
{}
impl<__Context__, __Components__, __Path__> SizeLister<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: SizeLister<__Context__>,
{
    fn sizes(__context__: &__Context__) -> Vec<u8> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as SizeLister<__Context__>>::sizes(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<SizeListerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<SizeListerComponent, __Context__, ()>
        + SizeLister<__Context__>,
{}
impl<__Context__> SizeLister<__Context__> for ListOne
where
    __Context__: HasName,
{
    fn sizes(__context__: &__Context__) -> Vec<u8> {
        ::alloc::boxed::box_assume_init_into_vec_unsafe(
            ::alloc::intrinsics::write_box_via_move(
                ::alloc::boxed::Box::new_uninit(),
                [__context__.name(1)],
            ),
        )
    }
}
impl<__Context__> IsProviderFor<SizeListerComponent, __Context__, ()> for ListOne
where
    __Context__: HasName,
{}
///Provider `ListOne` for [`SizeLister`].
pub struct ListOne;
fn main() {}
