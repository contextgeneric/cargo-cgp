#![feature(prelude_import)]
//! Providers without the requirements of their component, in modules that import the traits under
//! other names than their declarations'.
//!
//! `GreetNothing` declares neither requirement, and `TakeNothing` writes a bare `Item` that
//! `HasItemType` declares. The messages write each trait, the first provider trait included, by the
//! name that the module has, so `#[uses(Tagged<u8>)]` and `#[use_type(Items.Item)]` compile there.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod traits {
    use cgp::prelude::*;
    pub trait HasTag<Tag> {
        fn tag(&self) -> Tag;
    }
    impl<__Context__, Tag> HasTag<Tag> for __Context__
    where
        __Context__: TagGetter<__Context__, Tag>,
    {
        fn tag(&self) -> Tag {
            <__Context__ as TagGetter<__Context__, Tag>>::tag(self)
        }
    }
    ///Provider trait for [`HasTag`]. A provider imports this trait's component key, [`TagGetterComponent`], beside it.
    pub trait TagGetter<
        __Context__,
        Tag,
    >: IsProviderFor<TagGetterComponent, __Context__, (Tag)> {
        fn tag(__context__: &__Context__) -> Tag;
    }
    impl<__Provider__, __Context__, Tag> TagGetter<__Context__, Tag> for __Provider__
    where
        __Provider__: DelegateComponent<TagGetterComponent>
            + IsProviderFor<TagGetterComponent, __Context__, (Tag)>,
        <__Provider__ as DelegateComponent<
            TagGetterComponent,
        >>::Delegate: TagGetter<__Context__, Tag>,
    {
        fn tag(__context__: &__Context__) -> Tag {
            <<__Provider__ as DelegateComponent<
                TagGetterComponent,
            >>::Delegate as TagGetter<__Context__, Tag>>::tag(__context__)
        }
    }
    ///Component marker for [`HasTag`].
    pub struct TagGetterComponent;
    impl<__Context__, Tag> TagGetter<__Context__, Tag> for UseContext
    where
        __Context__: HasTag<Tag>,
    {
        fn tag(__context__: &__Context__) -> Tag {
            <__Context__ as HasTag<Tag>>::tag(__context__)
        }
    }
    impl<__Context__, Tag> IsProviderFor<TagGetterComponent, __Context__, (Tag)>
    for UseContext
    where
        __Context__: HasTag<Tag>,
    {}
    impl<__Context__, Tag, __Components__, __Path__> TagGetter<__Context__, Tag>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Tag)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Tag)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
        >>::Delegate: TagGetter<__Context__, Tag>,
    {
        fn tag(__context__: &__Context__) -> Tag {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
            >>::Delegate as TagGetter<__Context__, Tag>>::tag(__context__)
        }
    }
    impl<
        __Context__,
        Tag,
        __Components__,
        __Path__,
    > IsProviderFor<TagGetterComponent, __Context__, (Tag)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Tag)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Tag)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Tag)>>::Output,
        >>::Delegate: IsProviderFor<TagGetterComponent, __Context__, (Tag)>
            + TagGetter<__Context__, Tag>,
    {}
    pub trait HasItemType {
        type Item;
    }
    impl<__Context__> HasItemType for __Context__
    where
        __Context__: ItemTypeProvider<__Context__>,
    {
        type Item = <__Context__ as ItemTypeProvider<__Context__>>::Item;
    }
    ///Provider trait for [`HasItemType`]. A provider imports this trait's component key, [`ItemTypeProviderComponent`], beside it.
    pub trait ItemTypeProvider<
        __Context__,
    >: IsProviderFor<ItemTypeProviderComponent, __Context__, ()> {
        type Item;
    }
    impl<__Provider__, __Context__> ItemTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ItemTypeProviderComponent>
            + IsProviderFor<ItemTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            ItemTypeProviderComponent,
        >>::Delegate: ItemTypeProvider<__Context__>,
    {
        type Item = <<__Provider__ as DelegateComponent<
            ItemTypeProviderComponent,
        >>::Delegate as ItemTypeProvider<__Context__>>::Item;
    }
    mod __has_item_type {
        ///Component marker for [`HasItemType`](super::HasItemType).
        pub struct ItemTypeProviderComponent;
        ///The short name of the key of [`HasItemType`](super::HasItemType), for a `type` statement.
        pub mod item_type_provider {
            ///The short name of [`ItemTypeProviderComponent`](super::ItemTypeProviderComponent), for a `type` statement.
            pub type Item = super::ItemTypeProviderComponent;
        }
    }
    pub use __has_item_type::ItemTypeProviderComponent;
    pub use __has_item_type::item_type_provider;
    impl IsTypeComponent for item_type_provider::Item {}
    impl<__Context__> ItemTypeProvider<__Context__> for UseContext
    where
        __Context__: HasItemType,
    {
        type Item = <__Context__ as HasItemType>::Item;
    }
    impl<__Context__> IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasItemType,
    {}
    impl<__Context__, __Components__, __Path__> ItemTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: ItemTypeProvider<__Context__>,
    {
        type Item = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as ItemTypeProvider<__Context__>>::Item;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
            + ItemTypeProvider<__Context__>,
    {}
    impl<__Type__, __Context__> ItemTypeProvider<__Context__> for UseType<__Type__> {
        type Item = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> ItemTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ItemTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Item = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<ItemTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            ItemTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    pub trait CanGreet: HasTag<u8> + HasItemType {
        fn greet(&self) -> bool;
    }
    impl<__Context__> CanGreet for __Context__
    where
        __Context__: HasTag<u8> + HasItemType,
        __Context__: Greeter<__Context__>,
    {
        fn greet(&self) -> bool {
            <__Context__ as Greeter<__Context__>>::greet(self)
        }
    }
    ///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
    pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
    where
        __Context__: HasTag<u8> + HasItemType,
    {
        fn greet(__context__: &__Context__) -> bool;
    }
    impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
    where
        __Context__: HasTag<u8> + HasItemType,
        __Provider__: DelegateComponent<GreeterComponent>
            + IsProviderFor<GreeterComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) -> bool {
            <<__Provider__ as DelegateComponent<
                GreeterComponent,
            >>::Delegate as Greeter<__Context__>>::greet(__context__)
        }
    }
    ///Component marker for [`CanGreet`].
    pub struct GreeterComponent;
    impl<__Context__> Greeter<__Context__> for UseContext
    where
        __Context__: HasTag<u8> + HasItemType,
        __Context__: CanGreet,
    {
        fn greet(__context__: &__Context__) -> bool {
            <__Context__ as CanGreet>::greet(__context__)
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
    where
        __Context__: HasTag<u8> + HasItemType,
        __Context__: CanGreet,
    {}
    impl<__Context__, __Components__, __Path__> Greeter<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasTag<u8> + HasItemType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) -> bool {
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
        __Context__: HasTag<u8> + HasItemType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
            + Greeter<__Context__>,
    {}
    pub trait CanTake: HasItemType {
        fn take(&self, item: &<Self as HasItemType>::Item) -> bool;
    }
    impl<__Context__> CanTake for __Context__
    where
        __Context__: HasItemType,
        __Context__: Taker<__Context__>,
    {
        fn take(&self, item: &<Self as HasItemType>::Item) -> bool {
            <__Context__ as Taker<__Context__>>::take(self, item)
        }
    }
    ///Provider trait for [`CanTake`]. A provider imports this trait's component key, [`TakerComponent`], beside it.
    pub trait Taker<__Context__>: IsProviderFor<TakerComponent, __Context__, ()>
    where
        __Context__: HasItemType,
    {
        fn take(
            __context__: &__Context__,
            item: &<__Context__ as HasItemType>::Item,
        ) -> bool;
    }
    impl<__Provider__, __Context__> Taker<__Context__> for __Provider__
    where
        __Context__: HasItemType,
        __Provider__: DelegateComponent<TakerComponent>
            + IsProviderFor<TakerComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            TakerComponent,
        >>::Delegate: Taker<__Context__>,
    {
        fn take(
            __context__: &__Context__,
            item: &<__Context__ as HasItemType>::Item,
        ) -> bool {
            <<__Provider__ as DelegateComponent<
                TakerComponent,
            >>::Delegate as Taker<__Context__>>::take(__context__, item)
        }
    }
    ///Component marker for [`CanTake`].
    pub struct TakerComponent;
    impl<__Context__> Taker<__Context__> for UseContext
    where
        __Context__: HasItemType,
        __Context__: CanTake,
    {
        fn take(
            __context__: &__Context__,
            item: &<__Context__ as HasItemType>::Item,
        ) -> bool {
            <__Context__ as CanTake>::take(__context__, item)
        }
    }
    impl<__Context__> IsProviderFor<TakerComponent, __Context__, ()> for UseContext
    where
        __Context__: HasItemType,
        __Context__: CanTake,
    {}
    impl<__Context__, __Components__, __Path__> Taker<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasItemType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Taker<__Context__>,
    {
        fn take(
            __context__: &__Context__,
            item: &<__Context__ as HasItemType>::Item,
        ) -> bool {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Taker<__Context__>>::take(__context__, item)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<TakerComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Context__: HasItemType,
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<TakerComponent, __Context__, ()>
            + Taker<__Context__>,
    {}
}
pub mod requirements {
    use cgp::prelude::*;
    #[allow(unused_imports)]
    use super::traits::{
        Greeter as GreetProvider, GreeterComponent as GreetProviderComponent,
        HasItemType as Items, HasTag as Tagged,
    };
    impl<__Context__> GreetProvider<__Context__> for GreetNothing {
        fn greet(__context__: &__Context__) -> bool {
            true
        }
    }
    impl<__Context__> IsProviderFor<GreetProviderComponent, __Context__, ()>
    for GreetNothing {}
    ///Provider `GreetNothing` for [`GreetProvider`].
    pub struct GreetNothing;
}
pub mod bare_type {
    use cgp::prelude::*;
    #[allow(unused_imports)]
    use super::traits::{HasItemType as Items, Taker, TakerComponent};
    impl<__Context__> Taker<__Context__> for TakeNothing {
        fn take(__context__: &__Context__, _item: &Item) -> bool {
            true
        }
    }
    impl<__Context__> IsProviderFor<TakerComponent, __Context__, ()> for TakeNothing {}
    ///Provider `TakeNothing` for [`Taker`].
    pub struct TakeNothing;
}
fn main() {}
