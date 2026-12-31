#![feature(prelude_import)]
//! Inner providers of a component with two parameters, called without `#[use_provider]`.
//!
//! The help writes each parameter that the call fixes, as `Circle` and `u8`. It keeps the
//! component's own name, `Left`, where the tool cannot read the argument, as for `vec![left]`, and
//! where the type holds a lifetime, as for a string literal.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanCombine<Left, Right> {
    fn combine(&self, left: Left, right: &Right) -> f64;
}
impl<__Context__, Left, Right> CanCombine<Left, Right> for __Context__
where
    __Context__: Combiner<__Context__, Left, Right>,
{
    fn combine(&self, left: Left, right: &Right) -> f64 {
        <__Context__ as Combiner<__Context__, Left, Right>>::combine(self, left, right)
    }
}
///Provider trait for [`CanCombine`]. A provider imports this trait's component key, [`CombinerComponent`], beside it.
pub trait Combiner<
    __Context__,
    Left,
    Right,
>: IsProviderFor<CombinerComponent, __Context__, (Left, Right)> {
    fn combine(__context__: &__Context__, left: Left, right: &Right) -> f64;
}
impl<__Provider__, __Context__, Left, Right> Combiner<__Context__, Left, Right>
for __Provider__
where
    __Provider__: DelegateComponent<CombinerComponent>
        + IsProviderFor<CombinerComponent, __Context__, (Left, Right)>,
    <__Provider__ as DelegateComponent<
        CombinerComponent,
    >>::Delegate: Combiner<__Context__, Left, Right>,
{
    fn combine(__context__: &__Context__, left: Left, right: &Right) -> f64 {
        <<__Provider__ as DelegateComponent<
            CombinerComponent,
        >>::Delegate as Combiner<
            __Context__,
            Left,
            Right,
        >>::combine(__context__, left, right)
    }
}
///Component marker for [`CanCombine`].
pub struct CombinerComponent;
impl<__Context__, Left, Right> Combiner<__Context__, Left, Right> for UseContext
where
    __Context__: CanCombine<Left, Right>,
{
    fn combine(__context__: &__Context__, left: Left, right: &Right) -> f64 {
        <__Context__ as CanCombine<Left, Right>>::combine(__context__, left, right)
    }
}
impl<
    __Context__,
    Left,
    Right,
> IsProviderFor<CombinerComponent, __Context__, (Left, Right)> for UseContext
where
    __Context__: CanCombine<Left, Right>,
{}
impl<
    __Context__,
    Left,
    Right,
    __Components__,
    __Path__,
> Combiner<__Context__, Left, Right> for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Left.Right)>,
    __Components__: DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Left.Right)>>::Output,
    >,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Left.Right)>>::Output,
    >>::Delegate: Combiner<__Context__, Left, Right>,
{
    fn combine(__context__: &__Context__, left: Left, right: &Right) -> f64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Left.Right)>>::Output,
        >>::Delegate as Combiner<
            __Context__,
            Left,
            Right,
        >>::combine(__context__, left, right)
    }
}
impl<
    __Context__,
    Left,
    Right,
    __Components__,
    __Path__,
> IsProviderFor<CombinerComponent, __Context__, (Left, Right)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Left.Right)>,
    __Components__: DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Left.Right)>>::Output,
    >,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Left.Right)>>::Output,
    >>::Delegate: IsProviderFor<CombinerComponent, __Context__, (Left, Right)>
        + Combiner<__Context__, Left, Right>,
{}
pub mod shapes {
    pub struct Circle;
}
impl<__Context__, Left, Inner> Combiner<__Context__, Left, u8> for CombineTwice<Inner> {
    fn combine(__context__: &__Context__, left: Left, right: &u8) -> f64 {
        Inner::combine(
            __context__,
            ::alloc::boxed::box_assume_init_into_vec_unsafe(
                ::alloc::intrinsics::write_box_via_move(
                    ::alloc::boxed::Box::new_uninit(),
                    [left],
                ),
            ),
            &shapes::Circle,
        )
    }
}
impl<__Context__, Left, Inner> IsProviderFor<CombinerComponent, __Context__, (Left, u8)>
for CombineTwice<Inner> {}
///Provider `CombineTwice` for [`Combiner`].
pub struct CombineTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
impl<__Context__, Inner> Combiner<__Context__, u8, u8> for CombineText<Inner> {
    fn combine(__context__: &__Context__, left: u8, right: &u8) -> f64 {
        Inner::combine(__context__, "text", right)
    }
}
impl<__Context__, Inner> IsProviderFor<CombinerComponent, __Context__, (u8, u8)>
for CombineText<Inner> {}
///Provider `CombineText` for [`Combiner`].
pub struct CombineText<Inner>(pub ::core::marker::PhantomData<Inner>);
fn main() {}
