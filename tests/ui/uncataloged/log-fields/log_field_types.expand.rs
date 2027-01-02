#![feature(prelude_import)]
//! Log fields of generic, opaque, and associated types, and of a tuple.
//!
//! The help for a tuple logs it through `Debug`. A `Vec<T>` gets no help, since the tool asks for
//! `Debug` without the function's own bound `T: Debug`. `Items::Item` and an `impl Debug` get none
//! either: `#[uses]` reaches the types of the context alone, and an `impl Debug` has no name to
//! bound it by. The tool keeps rustc's `E0277` for the hidden type of a call, and for an associated
//! type of another one.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::fmt::Debug;
use cgp::prelude::*;
///The trait for the `log_tuple` operation.
pub trait LogTuple {
    ///The `log_tuple` operation.
    fn log_tuple(&self, item: &(u8, String));
}
impl<__Context__> LogTuple for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_tuple(&self, item: &(u8, String)) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                22u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["item"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(item);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("tuple"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_list` operation.
pub trait LogList<T: Debug> {
    ///The `log_list` operation.
    fn log_list(&self, items: &Vec<T>);
}
impl<__Context__, T: Debug> LogList<T> for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_list(&self, items: &Vec<T>) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                28u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["items"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(items);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("list"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_item` operation.
pub trait LogItem<Items: Iterator> {
    ///The `log_item` operation.
    fn log_item(&self, item: &Items::Item);
}
impl<__Context__, Items: Iterator> LogItem<Items> for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_item(&self, item: &Items::Item) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                34u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["item"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(item);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("item"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_opaque` operation.
pub trait LogOpaque {
    ///The `log_opaque` operation.
    fn log_opaque(&self, item: &impl Debug);
}
impl<__Context__> LogOpaque for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_opaque(&self, item: &impl Debug) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                40u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["item"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(item);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("opaque"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
fn hidden() -> impl Debug {
    1_u32
}
///The trait for the `log_hidden` operation.
pub trait LogHidden {
    ///The `log_hidden` operation.
    fn log_hidden(&self);
}
impl<__Context__> LogHidden for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_hidden(&self) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                50u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["item"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(hidden());
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("hidden"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
pub trait HasUserType {
    type User;
}
impl<__Context__> HasUserType for __Context__
where
    __Context__: UserTypeProvider<__Context__>,
{
    type User = <__Context__ as UserTypeProvider<__Context__>>::User;
}
///Provider trait for [`HasUserType`]. A provider imports this trait's component key, [`UserTypeProviderComponent`], beside it.
pub trait UserTypeProvider<
    __Context__,
>: IsProviderFor<UserTypeProviderComponent, __Context__, ()> {
    type User;
}
impl<__Provider__, __Context__> UserTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<UserTypeProviderComponent>
        + IsProviderFor<UserTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UserTypeProviderComponent,
    >>::Delegate: UserTypeProvider<__Context__>,
{
    type User = <<__Provider__ as DelegateComponent<
        UserTypeProviderComponent,
    >>::Delegate as UserTypeProvider<__Context__>>::User;
}
mod __has_user_type {
    ///Component marker for [`HasUserType`](super::HasUserType).
    pub struct UserTypeProviderComponent;
    ///The short name of the key of [`HasUserType`](super::HasUserType), for a `type` statement.
    pub mod user_type_provider {
        ///The short name of [`UserTypeProviderComponent`](super::UserTypeProviderComponent), for a `type` statement.
        pub type User = super::UserTypeProviderComponent;
    }
}
pub use __has_user_type::UserTypeProviderComponent;
pub use __has_user_type::user_type_provider;
impl IsTypeComponent for user_type_provider::User {}
impl<__Context__> UserTypeProvider<__Context__> for UseContext
where
    __Context__: HasUserType,
{
    type User = <__Context__ as HasUserType>::User;
}
impl<__Context__> IsProviderFor<UserTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasUserType,
{}
impl<__Context__, __Components__, __Path__> UserTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: UserTypeProvider<__Context__>,
{
    type User = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as UserTypeProvider<__Context__>>::User;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UserTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UserTypeProviderComponent, __Context__, ()>
        + UserTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> UserTypeProvider<__Context__> for UseType<__Type__> {
    type User = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<UserTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> UserTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UserTypeProviderComponent, Type = __Type__>,
{
    type User = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<UserTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UserTypeProviderComponent, Type = __Type__>,
{}
pub trait HasShopType {
    type Shop: HasUserType;
}
impl<__Context__> HasShopType for __Context__
where
    __Context__: ShopTypeProvider<__Context__>,
{
    type Shop = <__Context__ as ShopTypeProvider<__Context__>>::Shop;
}
///Provider trait for [`HasShopType`]. A provider imports this trait's component key, [`ShopTypeProviderComponent`], beside it.
pub trait ShopTypeProvider<
    __Context__,
>: IsProviderFor<ShopTypeProviderComponent, __Context__, ()> {
    type Shop: HasUserType;
}
impl<__Provider__, __Context__> ShopTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ShopTypeProviderComponent>
        + IsProviderFor<ShopTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        ShopTypeProviderComponent,
    >>::Delegate: ShopTypeProvider<__Context__>,
{
    type Shop = <<__Provider__ as DelegateComponent<
        ShopTypeProviderComponent,
    >>::Delegate as ShopTypeProvider<__Context__>>::Shop;
}
mod __has_shop_type {
    ///Component marker for [`HasShopType`](super::HasShopType).
    pub struct ShopTypeProviderComponent;
    ///The short name of the key of [`HasShopType`](super::HasShopType), for a `type` statement.
    pub mod shop_type_provider {
        ///The short name of [`ShopTypeProviderComponent`](super::ShopTypeProviderComponent), for a `type` statement.
        pub type Shop = super::ShopTypeProviderComponent;
    }
}
pub use __has_shop_type::ShopTypeProviderComponent;
pub use __has_shop_type::shop_type_provider;
impl IsTypeComponent for shop_type_provider::Shop {}
impl<__Context__> ShopTypeProvider<__Context__> for UseContext
where
    __Context__: HasShopType,
{
    type Shop = <__Context__ as HasShopType>::Shop;
}
impl<__Context__> IsProviderFor<ShopTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasShopType,
{}
impl<__Context__, __Components__, __Path__> ShopTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: ShopTypeProvider<__Context__>,
{
    type Shop = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as ShopTypeProvider<__Context__>>::Shop;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ShopTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ShopTypeProviderComponent, __Context__, ()>
        + ShopTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> ShopTypeProvider<__Context__> for UseType<__Type__>
where
    __Type__: HasUserType,
{
    type Shop = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<ShopTypeProviderComponent, __Context__, ()>
for UseType<__Type__>
where
    __Type__: HasUserType,
{}
impl<__Provider__, __Type__, __Context__> ShopTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Type__: HasUserType,
    __Provider__: TypeProvider<__Context__, ShopTypeProviderComponent, Type = __Type__>,
{
    type Shop = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<ShopTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Type__: HasUserType,
    __Provider__: TypeProvider<__Context__, ShopTypeProviderComponent, Type = __Type__>,
{}
///The trait for the `log_nested` operation.
pub trait LogNested: HasShopType {
    ///The `log_nested` operation.
    fn log_nested(&self, user: &<<Self as HasShopType>::Shop as HasUserType>::User);
}
impl<__Context__> LogNested for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasShopType,
{
    fn log_nested(&self, user: &<<Self as HasShopType>::Shop as HasUserType>::User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                67u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("nested"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[__cgp_log_value_0 as &dyn LogValue],
                        ),
                    },
                );
            }
        };
    }
}
fn main() {}
