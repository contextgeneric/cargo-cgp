#![feature(prelude_import)]
//! A misspelled `#[use_type]` import from a trait that the program imports under another name,
//! `HasScalarType as HasNumber`.
//!
//! rustc's message names `HasNumber`. The tool looks for a trait of that name and finds none, so it
//! leaves rustc's help, which respells the use and leaves the import wrong.
//!
//! CGP error class: unresolved imported abstract type (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/unresolved-imported-type.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod types {
    use cgp::prelude::*;
    pub trait HasScalarType {
        type Scalar;
    }
    impl<__Context__> HasScalarType for __Context__
    where
        __Context__: ScalarTypeProvider<__Context__>,
    {
        type Scalar = <__Context__ as ScalarTypeProvider<__Context__>>::Scalar;
    }
    ///Provider trait for [`HasScalarType`]. A provider imports this trait's component key, [`ScalarTypeProviderComponent`], beside it.
    pub trait ScalarTypeProvider<
        __Context__,
    >: IsProviderFor<ScalarTypeProviderComponent, __Context__, ()> {
        type Scalar;
    }
    impl<__Provider__, __Context__> ScalarTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ScalarTypeProviderComponent>
            + IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ScalarTypeProviderComponent,
        >>::Delegate: ScalarTypeProvider<__Context__>,
    {
        type Scalar = <<__Provider__ as DelegateComponent<
            ScalarTypeProviderComponent,
        >>::Delegate as ScalarTypeProvider<__Context__>>::Scalar;
    }
    ///Component marker for [`HasScalarType`].
    pub struct ScalarTypeProviderComponent;
    impl<__Context__> ScalarTypeProvider<__Context__> for UseContext
    where
        __Context__: HasScalarType,
    {
        type Scalar = <__Context__ as HasScalarType>::Scalar;
    }
    impl<__Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasScalarType,
    {}
    impl<__Context__, __Components__, __Path__> ScalarTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ScalarTypeProvider<__Context__>,
    {
        type Scalar = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ScalarTypeProvider<__Context__>>::Scalar;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
            + ScalarTypeProvider<__Context__>,
    {}
    impl<Scalar, __Context__> ScalarTypeProvider<__Context__> for UseType<Scalar> {
        type Scalar = Scalar;
    }
    impl<Scalar, __Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
    for UseType<Scalar> {}
    impl<__Provider__, Scalar, __Context__> ScalarTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ScalarTypeProviderComponent,
            Type = Scalar,
        >,
    {
        type Scalar = Scalar;
    }
    impl<
        __Provider__,
        Scalar,
        __Context__,
    > IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ScalarTypeProviderComponent,
            Type = Scalar,
        >,
    {}
}
use types::HasScalarType as HasNumber;
///The trait for the `get_scalar` operation.
pub trait GetScalar: HasNumber {
    ///The `get_scalar` operation.
    fn get_scalar(&self) -> <Self as HasNumber>::Scalr;
}
impl<__Context__> GetScalar for __Context__
where
    Self: HasNumber,
{
    fn get_scalar(&self) -> <Self as HasNumber>::Scalr {
        ::core::panicking::todo_default_msg()
    }
}
fn main() {}
