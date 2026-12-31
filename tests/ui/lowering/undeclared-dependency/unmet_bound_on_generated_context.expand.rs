#![feature(prelude_import)]
//! A `#[cgp_fn]` and a component whose signatures hold `Named<Self>`, a type that needs `HasName`
//! of the context.
//!
//! No provider sits at these carets, so the errors are no undeclared requirement of a component,
//! and the tool leaves rustc's `E0277`s. They name the generated `__Context__`.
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
pub struct Named<T: HasName>(pub core::marker::PhantomData<T>);
///The trait for the `make_named` operation.
pub trait MakeNamed {
    ///The `make_named` operation.
    fn make_named(&self) -> Option<Named<Self>>;
}
impl<__Context__> MakeNamed for __Context__ {
    fn make_named(&self) -> Option<Named<Self>> {
        None
    }
}
pub trait CanMake {
    fn make(&self) -> Option<Named<Self>>;
}
impl<__Context__> CanMake for __Context__
where
    __Context__: Maker<__Context__>,
{
    fn make(&self) -> Option<Named<Self>> {
        <__Context__ as Maker<__Context__>>::make(self)
    }
}
///Provider trait for [`CanMake`]. A provider imports this trait's component key, [`MakerComponent`], beside it.
pub trait Maker<__Context__>: IsProviderFor<MakerComponent, __Context__, ()> {
    fn make(__context__: &__Context__) -> Option<Named<__Context__>>;
}
impl<__Provider__, __Context__> Maker<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<MakerComponent>
        + IsProviderFor<MakerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<MakerComponent>>::Delegate: Maker<__Context__>,
{
    fn make(__context__: &__Context__) -> Option<Named<__Context__>> {
        <<__Provider__ as DelegateComponent<
            MakerComponent,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
///Component marker for [`CanMake`].
pub struct MakerComponent;
impl<__Context__> Maker<__Context__> for UseContext
where
    __Context__: CanMake,
{
    fn make(__context__: &__Context__) -> Option<Named<__Context__>> {
        <__Context__ as CanMake>::make(__context__)
    }
}
impl<__Context__> IsProviderFor<MakerComponent, __Context__, ()> for UseContext
where
    __Context__: CanMake,
{}
impl<__Context__, __Components__, __Path__> Maker<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Maker<__Context__>,
{
    fn make(__context__: &__Context__) -> Option<Named<__Context__>> {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Maker<__Context__>>::make(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<MakerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<MakerComponent, __Context__, ()> + Maker<__Context__>,
{}
fn main() {}
