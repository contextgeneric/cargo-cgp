#![feature(prelude_import)]
//! Another type under the short name of a key, in each form of a `type` statement.
//!
//! `use std::fmt::Error;` takes the place of `cgp::core::error::error_type_provider::Error`, so the
//! statements of `Plain`, `List`, and `ByPath` name a type that is no key. In the list, the key
//! `Label` beside it is right. `Slot<T>` of `Generic` has a parameter of the statement, and no
//! abstract type is called `Slot`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::fmt::Error;
use cgp::prelude::*;
use crate::label_type_provider::Label;
pub trait HasLabelType {
    type Label;
}
impl<__Context__> HasLabelType for __Context__
where
    __Context__: LabelTypeProvider<__Context__>,
{
    type Label = <__Context__ as LabelTypeProvider<__Context__>>::Label;
}
///Provider trait for [`HasLabelType`]. A provider imports this trait's component key, [`LabelTypeProviderComponent`], beside it.
pub trait LabelTypeProvider<
    __Context__,
>: IsProviderFor<LabelTypeProviderComponent, __Context__, ()> {
    type Label;
}
impl<__Provider__, __Context__> LabelTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<LabelTypeProviderComponent>
        + IsProviderFor<LabelTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        LabelTypeProviderComponent,
    >>::Delegate: LabelTypeProvider<__Context__>,
{
    type Label = <<__Provider__ as DelegateComponent<
        LabelTypeProviderComponent,
    >>::Delegate as LabelTypeProvider<__Context__>>::Label;
}
mod __has_label_type {
    ///Component marker for [`HasLabelType`](super::HasLabelType).
    pub struct LabelTypeProviderComponent;
    ///The short name of the key of [`HasLabelType`](super::HasLabelType), for a `type` statement.
    pub mod label_type_provider {
        ///The short name of [`LabelTypeProviderComponent`](super::LabelTypeProviderComponent), for a `type` statement.
        pub type Label = super::LabelTypeProviderComponent;
    }
}
pub use __has_label_type::LabelTypeProviderComponent;
pub use __has_label_type::label_type_provider;
impl IsTypeComponent for label_type_provider::Label {}
impl<__Context__> LabelTypeProvider<__Context__> for UseContext
where
    __Context__: HasLabelType,
{
    type Label = <__Context__ as HasLabelType>::Label;
}
impl<__Context__> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasLabelType,
{}
impl<__Context__, __Components__, __Path__> LabelTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: LabelTypeProvider<__Context__>,
{
    type Label = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as LabelTypeProvider<__Context__>>::Label;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
        + LabelTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> LabelTypeProvider<__Context__> for UseType<__Type__> {
    type Label = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> LabelTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, LabelTypeProviderComponent, Type = __Type__>,
{
    type Label = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<LabelTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, LabelTypeProviderComponent, Type = __Type__>,
{}
pub struct Slot<T>(pub T);
pub struct AppError;
pub struct Plain;
impl DelegateComponent<Error> for Plain
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
for Plain
where
    UseType<AppError>: IsProviderFor<Error, __Context__, __Params__>,
{}
pub struct List;
impl DelegateComponent<Label> for List
where
    TypeKey<Label>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
for List
where
    UseType<AppError>: IsProviderFor<Label, __Context__, __Params__>,
{}
impl DelegateComponent<Error> for List
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
for List
where
    UseType<AppError>: IsProviderFor<Error, __Context__, __Params__>,
{}
pub struct ByPath;
impl<__Key__, __Value__> DelegateComponent<__Key__> for ByPath
where
    __Key__: DefaultNamespace<ByPath, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for ByPath
where
    __Key__: DefaultNamespace<ByPath, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
impl<
    __Wildcard__,
> DelegateComponent<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<Symbol!("error"), PathCons<Error, __Wildcard__>>,
        >,
    >,
> for ByPath
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<
    __Wildcard__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<
    PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<Symbol!("error"), PathCons<Error, __Wildcard__>>,
        >,
    >,
    __Context__,
    __Params__,
> for ByPath
where
    UseType<
        AppError,
    >: IsProviderFor<
        PathCons<
            Symbol!("cgp"),
            PathCons<
                Symbol!("core"),
                PathCons<Symbol!("error"), PathCons<Error, __Wildcard__>>,
            >,
        >,
        __Context__,
        __Params__,
    >,
{}
pub struct Generic;
impl<T> DelegateComponent<Slot<T>> for Generic
where
    TypeKey<Slot<T>>: ::core::marker::Sized,
{
    type Delegate = UseType<Vec<T>>;
}
impl<T, __Context__, __Params__: ?Sized> IsProviderFor<Slot<T>, __Context__, __Params__>
for Generic
where
    UseType<Vec<T>>: IsProviderFor<Slot<T>, __Context__, __Params__>,
{}
fn main() {}
