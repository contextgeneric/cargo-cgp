#![feature(prelude_import)]
//! Log fields that are not `LogValue`s in a `#[cgp_impl]` provider, an `async` function, and a
//! `#[cgp_module]`.
//!
//! The tool words the first two as in a `#[cgp_fn]`, and `Item`, a type of the module, as any other
//! type. `Price` holds an abstract type, so the macro puts its struct into a hidden module. The
//! error names `Price` as an abstract type, and its help bounds that type in `#[uses]`, although a
//! bound of `Rate` by `Debug` is enough for `?price`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct User;
#[automatically_derived]
impl ::core::fmt::Debug for User {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "User")
    }
}
pub trait CanLogUser {
    fn log_user(&self, user: &User);
}
impl<__Context__> CanLogUser for __Context__
where
    __Context__: UserLogger<__Context__>,
{
    fn log_user(&self, user: &User) {
        <__Context__ as UserLogger<__Context__>>::log_user(self, user)
    }
}
///Provider trait for [`CanLogUser`]. A provider imports this trait's component key, [`UserLoggerComponent`], beside it.
pub trait UserLogger<__Context__>: IsProviderFor<UserLoggerComponent, __Context__, ()> {
    fn log_user(__context__: &__Context__, user: &User);
}
impl<__Provider__, __Context__> UserLogger<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<UserLoggerComponent>
        + IsProviderFor<UserLoggerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        UserLoggerComponent,
    >>::Delegate: UserLogger<__Context__>,
{
    fn log_user(__context__: &__Context__, user: &User) {
        <<__Provider__ as DelegateComponent<
            UserLoggerComponent,
        >>::Delegate as UserLogger<__Context__>>::log_user(__context__, user)
    }
}
///Component marker for [`CanLogUser`].
pub struct UserLoggerComponent;
impl<__Context__> UserLogger<__Context__> for UseContext
where
    __Context__: CanLogUser,
{
    fn log_user(__context__: &__Context__, user: &User) {
        <__Context__ as CanLogUser>::log_user(__context__, user)
    }
}
impl<__Context__> IsProviderFor<UserLoggerComponent, __Context__, ()> for UseContext
where
    __Context__: CanLogUser,
{}
impl<__Context__, __Components__, __Path__> UserLogger<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: UserLogger<__Context__>,
{
    fn log_user(__context__: &__Context__, user: &User) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as UserLogger<__Context__>>::log_user(__context__, user)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<UserLoggerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<UserLoggerComponent, __Context__, ()>
        + UserLogger<__Context__>,
{}
impl<__Context__> UserLogger<__Context__> for LogUser
where
    __Context__: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_user(__context__: &__Context__, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                29u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["user"];
            if <__Context__ as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                <__Context__ as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("user"),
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
impl<__Context__> IsProviderFor<UserLoggerComponent, __Context__, ()> for LogUser
where
    __Context__: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{}
///Provider `LogUser` for [`UserLogger`].
pub struct LogUser;
///The trait for the `log_later` operation.
pub trait LogLater {
    ///The `log_later` operation.
    async fn log_later(&self, user: &User);
}
impl<__Context__> LogLater for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    async fn log_later(&self, user: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                37u32,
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
                        message: format_args!("later"),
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
pub trait HasRateType {
    type Rate;
}
impl<__Context__> HasRateType for __Context__
where
    __Context__: RateTypeProvider<__Context__>,
{
    type Rate = <__Context__ as RateTypeProvider<__Context__>>::Rate;
}
///Provider trait for [`HasRateType`]. A provider imports this trait's component key, [`RateTypeProviderComponent`], beside it.
pub trait RateTypeProvider<
    __Context__,
>: IsProviderFor<RateTypeProviderComponent, __Context__, ()> {
    type Rate;
}
impl<__Provider__, __Context__> RateTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<RateTypeProviderComponent>
        + IsProviderFor<RateTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        RateTypeProviderComponent,
    >>::Delegate: RateTypeProvider<__Context__>,
{
    type Rate = <<__Provider__ as DelegateComponent<
        RateTypeProviderComponent,
    >>::Delegate as RateTypeProvider<__Context__>>::Rate;
}
mod __has_rate_type {
    ///Component marker for [`HasRateType`](super::HasRateType).
    pub struct RateTypeProviderComponent;
    ///The short name of the key of [`HasRateType`](super::HasRateType), for a `type` statement.
    pub mod rate_type_provider {
        ///The short name of [`RateTypeProviderComponent`](super::RateTypeProviderComponent), for a `type` statement.
        pub type Rate = super::RateTypeProviderComponent;
    }
}
pub use __has_rate_type::RateTypeProviderComponent;
pub use __has_rate_type::rate_type_provider;
impl IsTypeComponent for rate_type_provider::Rate {}
impl<__Context__> RateTypeProvider<__Context__> for UseContext
where
    __Context__: HasRateType,
{
    type Rate = <__Context__ as HasRateType>::Rate;
}
impl<__Context__> IsProviderFor<RateTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasRateType,
{}
impl<__Context__, __Components__, __Path__> RateTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: RateTypeProvider<__Context__>,
{
    type Rate = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as RateTypeProvider<__Context__>>::Rate;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<RateTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<RateTypeProviderComponent, __Context__, ()>
        + RateTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> RateTypeProvider<__Context__> for UseType<__Type__> {
    type Rate = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<RateTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> RateTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, RateTypeProviderComponent, Type = __Type__>,
{
    type Rate = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<RateTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, RateTypeProviderComponent, Type = __Type__>,
{}
mod ports {
    use super::HasRateType;
    #[doc(hidden)]
    pub mod ports_types {
        #[allow(unused_imports)]
        use super::*;
        pub struct Price<Rate> {
            pub rate: Rate,
        }
        #[automatically_derived]
        impl<Rate: ::core::fmt::Debug> ::core::fmt::Debug for Price<Rate> {
            #[inline]
            #[rustc_trivial_field_reads]
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field1_finish(
                    f,
                    "Price rate",
                    &&self.rate,
                )
            }
        }
    }
    pub struct Item;
    #[automatically_derived]
    impl ::core::fmt::Debug for Item {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "Item")
        }
    }
    pub type Price<Context> = ports_types::Price<<Context as HasRateType>::Rate>;
    ///The trait for the `ports` module.
    pub trait Ports: HasRateType {
        ///The `Item` type.
        type Item;
        ///The `Price` type.
        type Price;
        ///The `log_item` operation.
        fn log_item(&self, item: &Self::Item);
        ///The `log_price` operation.
        fn log_price(&self, price: &Self::Price);
    }
    impl<__Context__> Ports for __Context__
    where
        Self: CanFilterLog<LevelInfo>
            + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
        Self: HasRateType,
    {
        ///The `Item` type.
        type Item = Item;
        ///The `Price` type.
        type Price = Price<Self>;
        fn log_item(&self, item: &Self::Item) {
            {
                static __CGP_LOG_SITE: LogSite = LogSite::new(
                    "ui::ports",
                    "ui::ports",
                    "src/main.rs",
                    60u32,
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
        fn log_price(&self, price: &Self::Price) {
            {
                static __CGP_LOG_SITE: LogSite = LogSite::new(
                    "ui::ports",
                    "ui::ports",
                    "src/main.rs",
                    64u32,
                );
                const __CGP_LOG_KEYS: &[&str; 1] = &["price"];
                if <Self as CanFilterLog<
                    LevelInfo,
                >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                    let __cgp_log_value_0 = &(price);
                    <Self as CanLogWithContext<
                        LevelInfo,
                        LogEvent<'_>,
                    >>::log_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        LevelInfo,
                        LogEvent {
                            site: &__CGP_LOG_SITE,
                            message: format_args!("price"),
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
}
pub use ports::*;
fn main() {}
