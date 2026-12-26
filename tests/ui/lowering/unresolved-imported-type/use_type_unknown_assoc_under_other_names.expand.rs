#![feature(prelude_import)]
//! Misspelled `#[use_type]` imports from traits that the program knows by another name: from a glob
//! over a re-export, by the path of a re-export with an alias, and from a trait whose two types are
//! known under a renamed import.
//!
//! rustc's messages write the program's name. The tool looks for a trait declared by that name and
//! finds none, so it leaves rustc's help, which respells the use and leaves the import wrong.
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
    pub trait HasShape {
        type Outline;
        type Surface;
    }
    pub mod public {
        pub use super::HasScalarType as ScalarType;
    }
}
use types::HasShape as Shape;
use types::public::*;
///The trait for the `from_glob` operation.
pub trait FromGlob: ScalarType {
    ///The `from_glob` operation.
    fn from_glob(&self) -> <Self as ScalarType>::Scalr;
}
impl<__Context__> FromGlob for __Context__
where
    Self: ScalarType,
{
    fn from_glob(&self) -> <Self as ScalarType>::Scalr {
        ::core::panicking::todo_default_msg()
    }
}
///The trait for the `from_path` operation.
pub trait FromPath: types::public::ScalarType {
    ///The `from_path` operation.
    fn from_path(&self) -> <Self as types::public::ScalarType>::Weight;
}
impl<__Context__> FromPath for __Context__
where
    Self: types::public::ScalarType,
{
    fn from_path(&self) -> <Self as types::public::ScalarType>::Weight {
        ::core::panicking::todo_default_msg()
    }
}
///The trait for the `from_import` operation.
pub trait FromImport: Shape {
    ///The `from_import` operation.
    fn from_import(&self) -> <Self as Shape>::Outlin;
}
impl<__Context__> FromImport for __Context__
where
    Self: Shape,
{
    fn from_import(&self) -> <Self as Shape>::Outlin {
        ::core::panicking::todo_default_msg()
    }
}
fn main() {}
