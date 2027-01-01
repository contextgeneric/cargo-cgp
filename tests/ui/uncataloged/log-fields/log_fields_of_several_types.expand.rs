#![feature(prelude_import)]
//! Log calls with several fields that are not `LogValue`s, of one type and of several.
//!
//! rustc reports each type once at the call's one caret, whichever fields have it. Each
//! `[CGP-E083]` names every field of its type, as `seller` and `buyer`, and the two types named
//! `User` stay apart. A field held by value and one behind a reference count as one type, and
//! `?user` is no field that can fail.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::marker::PhantomData;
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
pub struct Shop;
#[automatically_derived]
impl ::core::fmt::Debug for Shop {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Shop")
    }
}
pub mod archive {
    pub struct User;
    #[automatically_derived]
    impl ::core::fmt::Debug for User {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "User")
        }
    }
}
pub struct Name<'a>(pub &'a str);
#[automatically_derived]
impl<'a> ::core::fmt::Debug for Name<'a> {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field1_finish(f, "Name", &&self.0)
    }
}
pub trait HasOwnerType {
    type Owner;
}
impl<__Context__> HasOwnerType for __Context__
where
    __Context__: OwnerTypeProvider<__Context__>,
{
    type Owner = <__Context__ as OwnerTypeProvider<__Context__>>::Owner;
}
///Provider trait for [`HasOwnerType`]. A provider imports this trait's component key, [`OwnerTypeProviderComponent`], beside it.
pub trait OwnerTypeProvider<
    __Context__,
>: IsProviderFor<OwnerTypeProviderComponent, __Context__, ()> {
    type Owner;
}
impl<__Provider__, __Context__> OwnerTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<OwnerTypeProviderComponent>
        + IsProviderFor<OwnerTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        OwnerTypeProviderComponent,
    >>::Delegate: OwnerTypeProvider<__Context__>,
{
    type Owner = <<__Provider__ as DelegateComponent<
        OwnerTypeProviderComponent,
    >>::Delegate as OwnerTypeProvider<__Context__>>::Owner;
}
mod __has_owner_type {
    ///Component marker for [`HasOwnerType`](super::HasOwnerType).
    pub struct OwnerTypeProviderComponent;
    ///The short name of the key of [`HasOwnerType`](super::HasOwnerType), for a `type` statement.
    pub mod owner_type_provider {
        ///The short name of [`OwnerTypeProviderComponent`](super::OwnerTypeProviderComponent), for a `type` statement.
        pub type Owner = super::OwnerTypeProviderComponent;
    }
}
pub use __has_owner_type::OwnerTypeProviderComponent;
pub use __has_owner_type::owner_type_provider;
impl IsTypeComponent for owner_type_provider::Owner {}
impl<__Context__> OwnerTypeProvider<__Context__> for UseContext
where
    __Context__: HasOwnerType,
{
    type Owner = <__Context__ as HasOwnerType>::Owner;
}
impl<__Context__> IsProviderFor<OwnerTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasOwnerType,
{}
impl<__Context__, __Components__, __Path__> OwnerTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: OwnerTypeProvider<__Context__>,
{
    type Owner = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as OwnerTypeProvider<__Context__>>::Owner;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<OwnerTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<OwnerTypeProviderComponent, __Context__, ()>
        + OwnerTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> OwnerTypeProvider<__Context__> for UseType<__Type__> {
    type Owner = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<OwnerTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> OwnerTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, OwnerTypeProviderComponent, Type = __Type__>,
{
    type Owner = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<OwnerTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, OwnerTypeProviderComponent, Type = __Type__>,
{}
///The trait for the `log_pair_beside_other` operation.
pub trait LogPairBesideOther {
    ///The `log_pair_beside_other` operation.
    fn log_pair_beside_other(&self, seller: &User, shop: &Shop, buyer: &User);
}
impl<__Context__> LogPairBesideOther for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_pair_beside_other(&self, seller: &User, shop: &Shop, buyer: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                39u32,
            );
            const __CGP_LOG_KEYS: &[&str; 4] = &["seller", "id", "shop", "buyer"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(seller);
                let __cgp_log_value_1 = &(1_u32);
                let __cgp_log_value_2 = &(shop);
                let __cgp_log_value_3 = &(buyer);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("sale"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[
                                __cgp_log_value_0 as &dyn LogValue,
                                __cgp_log_value_1 as &dyn LogValue,
                                __cgp_log_value_2 as &dyn LogValue,
                                __cgp_log_value_3 as &dyn LogValue,
                            ],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_abstract_pair` operation.
pub trait LogAbstractPair: HasOwnerType {
    ///The `log_abstract_pair` operation.
    fn log_abstract_pair(
        &self,
        old: &<Self as HasOwnerType>::Owner,
        new: &<Self as HasOwnerType>::Owner,
    );
}
impl<__Context__> LogAbstractPair for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasOwnerType,
{
    fn log_abstract_pair(
        &self,
        old: &<Self as HasOwnerType>::Owner,
        new: &<Self as HasOwnerType>::Owner,
    ) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                46u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["old", "new"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(old);
                let __cgp_log_value_1 = &(new);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("owner"),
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
///The trait for the `log_generic_pair` operation.
pub trait LogGenericPair<T, U> {
    ///The `log_generic_pair` operation.
    fn log_generic_pair(&self, first: &T, second: &U, third: &T);
}
impl<__Context__, T, U> LogGenericPair<T, U> for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_generic_pair(&self, first: &T, second: &U, third: &T) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                52u32,
            );
            const __CGP_LOG_KEYS: &[&str; 3] = &["first", "second", "third"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(first);
                let __cgp_log_value_1 = &(second);
                let __cgp_log_value_2 = &(third);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("generic"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[
                                __cgp_log_value_0 as &dyn LogValue,
                                __cgp_log_value_1 as &dyn LogValue,
                                __cgp_log_value_2 as &dyn LogValue,
                            ],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_same_name` operation.
pub trait LogSameName {
    ///The `log_same_name` operation.
    fn log_same_name(&self, user: &User, old: &archive::User);
}
impl<__Context__> LogSameName for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_same_name(&self, user: &User, old: &archive::User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                58u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["user", "old"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                let __cgp_log_value_1 = &(old);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("same name"),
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
///The trait for the `log_borrowed` operation.
pub trait LogBorrowed {
    ///The `log_borrowed` operation.
    fn log_borrowed(&self, name: &Name<'_>, nick: Option<&str>);
}
impl<__Context__> LogBorrowed for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_borrowed(&self, name: &Name<'_>, nick: Option<&str>) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                64u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["name", "nick"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(name);
                let __cgp_log_value_1 = &(nick);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("borrowed"),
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
///The trait for the `log_owned_beside_borrowed` operation.
pub trait LogOwnedBesideBorrowed {
    ///The `log_owned_beside_borrowed` operation.
    fn log_owned_beside_borrowed(&self, first: User, second: &User);
}
impl<__Context__> LogOwnedBesideBorrowed for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_owned_beside_borrowed(&self, first: User, second: &User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                70u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["first", "second"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(first);
                let __cgp_log_value_1 = &(second);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("owned"),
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
///The trait for the `log_in_shorthand` operation.
pub trait LogInShorthand {
    ///The `log_in_shorthand` operation.
    fn log_in_shorthand(&self, user: &User, shop: &Shop);
}
impl<__Context__> LogInShorthand for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_in_shorthand(&self, user: &User, shop: &Shop) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                76u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["user", "shop"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(user);
                let __cgp_log_value_1 = &(shop);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("shorthand"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[
                                &LogDebug(__cgp_log_value_0) as &dyn LogValue,
                                __cgp_log_value_1 as &dyn LogValue,
                            ],
                        ),
                    },
                );
            }
        };
    }
}
///The trait for the `log_tags` operation.
pub trait LogTags {
    ///The `log_tags` operation.
    fn log_tags(
        &self,
        city: PhantomData<Symbol!("city")>,
        name: PhantomData<Symbol!("name")>,
    );
}
impl<__Context__> LogTags for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
{
    fn log_tags(
        &self,
        city: PhantomData<Symbol!("city")>,
        name: PhantomData<Symbol!("name")>,
    ) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                82u32,
            );
            const __CGP_LOG_KEYS: &[&str; 2] = &["city", "name"];
            if <Self as CanFilterLog<
                LevelInfo,
            >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                let __cgp_log_value_0 = &(city);
                let __cgp_log_value_1 = &(name);
                <Self as CanLogWithContext<
                    LevelInfo,
                    LogEvent<'_>,
                >>::log_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("tags"),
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
fn main() {}
