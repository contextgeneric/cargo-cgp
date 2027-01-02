#![feature(prelude_import)]
//! Log fields whose types stand for another type, by a bound of the function or by an impl.
//!
//! `log_pinned` fixes the abstract `User` to `Account`, and `log_item_of_abstract` names the
//! abstract type through another one. Each error names the type that the field has in the end, with
//! the help for that type. The two fields of `log_item_beside_type` have one type under two names,
//! and one error names both.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Account;
#[automatically_derived]
impl ::core::fmt::Debug for Account {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Account")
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
pub trait HasItem {
    type Item;
}
impl<T> HasItem for Vec<T> {
    type Item = T;
}
///The trait for the `log_pinned` operation.
pub trait LogPinned: HasUserType {
    ///The `log_pinned` operation.
    fn log_pinned(&self, user: &<Self as HasUserType>::User);
}
impl<__Context__> LogPinned for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasUserType<User = Account>,
{
    fn log_pinned(&self, user: &<Self as HasUserType>::User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                35u32,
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
                        message: format_args!("pinned"),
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
///The trait for the `log_item_of_abstract` operation.
pub trait LogItemOfAbstract: HasUserType {
    ///The `log_item_of_abstract` operation.
    fn log_item_of_abstract(
        &self,
        user: &<Vec<<Self as HasUserType>::User> as HasItem>::Item,
    );
}
impl<__Context__> LogItemOfAbstract for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasUserType,
{
    fn log_item_of_abstract(
        &self,
        user: &<Vec<<Self as HasUserType>::User> as HasItem>::Item,
    ) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                42u32,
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
                        message: format_args!("abstract"),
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
///The trait for the `log_item_beside_type` operation.
pub trait LogItemBesideType {
    ///The `log_item_beside_type` operation.
    fn log_item_beside_type(
        &self,
        item: &<Vec<Account> as HasItem>::Item,
        account: &Account,
    );
}
impl<__Context__> LogItemBesideType for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_item_beside_type(
        &self,
        item: &<Vec<Account> as HasItem>::Item,
        account: &Account,
    ) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                48u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["item", "account"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(item);
                let __cgp_log_value_1 = &(account);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("same type"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[
                                __cgp_log_value_0 as &dyn LogValue,
                                __cgp_log_value_1 as &dyn LogValue,
                            ],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_copied` operation.
pub trait LogCopied {
    ///The `log_copied` operation.
    fn log_copied(&self, account: &Account);
}
impl<__Context__> LogCopied for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_copied(&self, account: &Account) {
        let copied = account;
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                55u32,
            );
            const __CGP_LOG_KEYS: &[&str; 1] = &["copied"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(copied);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("copied"),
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
