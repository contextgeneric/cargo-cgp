#![feature(prelude_import)]
//! The unregistered-namespace-path failure (as in
//! `unregistered_prefix_path`), but with the prefixed component defined
//! in a *sub-module* and filed under a multi-segment path, so rustc prints the component
//! segment module-qualified (`finance::QuantityTypeProviderComponent`). The `resugar_path`
//! post-processor folds such a qualified segment to its final identifier, so the redirect path
//! reads as `Path!(@app.finance.types.QuantityTypeProviderComponent)` rather than a raw
//! `PathCons<…>` spine. It pins the multi-module case the single-module fixtures do not
//! exercise, where an unfolded spine would appear in the chain.
//!
//! `App` joins `DefaultNamespace`, which routes the prefixed `QuantityTypeProviderComponent`
//! to `@app.finance.types.QuantityTypeProviderComponent`, but nothing ever terminates that
//! path with a provider, so the lookup finds no delegate and the `check_components!` fails.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
use finance::*;
pub mod finance {
    use cgp::prelude::*;
    pub trait HasQuantityType {
        type Quantity;
    }
    impl<__Context__> HasQuantityType for __Context__
    where
        __Context__: QuantityTypeProvider<__Context__>,
    {
        type Quantity = <__Context__ as QuantityTypeProvider<__Context__>>::Quantity;
    }
    ///Provider trait for [`HasQuantityType`]. A provider imports this trait's component key, [`QuantityTypeProviderComponent`], beside it.
    pub trait QuantityTypeProvider<
        __Context__,
    >: IsProviderFor<QuantityTypeProviderComponent, __Context__, ()> {
        type Quantity;
    }
    impl<__Provider__, __Context__> QuantityTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<QuantityTypeProviderComponent>
            + IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            QuantityTypeProviderComponent,
        >>::Delegate: QuantityTypeProvider<__Context__>,
    {
        type Quantity = <<__Provider__ as DelegateComponent<
            QuantityTypeProviderComponent,
        >>::Delegate as QuantityTypeProvider<__Context__>>::Quantity;
    }
    mod __has_quantity_type {
        ///Component marker for [`HasQuantityType`](super::HasQuantityType).
        pub struct QuantityTypeProviderComponent;
        ///The short name of the key of [`HasQuantityType`](super::HasQuantityType), for a `type` statement.
        pub mod quantity_type_provider {
            ///The short name of [`QuantityTypeProviderComponent`](super::QuantityTypeProviderComponent), for a `type` statement.
            pub type Quantity = super::QuantityTypeProviderComponent;
        }
    }
    pub use __has_quantity_type::QuantityTypeProviderComponent;
    pub use __has_quantity_type::quantity_type_provider;
    impl IsTypeComponent for quantity_type_provider::Quantity {}
    impl<__Context__> QuantityTypeProvider<__Context__> for UseContext
    where
        __Context__: HasQuantityType,
    {
        type Quantity = <__Context__ as HasQuantityType>::Quantity;
    }
    impl<__Context__> IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasQuantityType,
    {}
    impl<__Context__, __Components__, __Path__> QuantityTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: QuantityTypeProvider<__Context__>,
    {
        type Quantity = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as QuantityTypeProvider<__Context__>>::Quantity;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
            + QuantityTypeProvider<__Context__>,
    {}
    impl<__Components__> DefaultNamespace<__Components__>
    for QuantityTypeProviderComponent {
        type Delegate = RedirectLookup<
            __Components__,
            Path!(@app.finance.types.QuantityTypeProviderComponent),
        >;
    }
    impl<__Type__, __Context__> QuantityTypeProvider<__Context__> for UseType<__Type__> {
        type Quantity = __Type__;
    }
    impl<
        __Type__,
        __Context__,
    > IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> QuantityTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            QuantityTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Quantity = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<QuantityTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            QuantityTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub struct App;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
impl<
    __Key__,
    __Value__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Key__, __Context__, __Params__> for App
where
    __Key__: DefaultNamespace<App, Delegate = __Value__>,
    __Value__: IsProviderFor<__Key__, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<QuantityTypeProviderComponent, ()> for App {}
fn main() {}
