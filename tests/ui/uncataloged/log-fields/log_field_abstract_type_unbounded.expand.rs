#![feature(prelude_import)]
//! A `#[handle_log]` function that logs a field of an abstract type without a `LogValue` bound.
//!
//! `greet_user` imports `User` with `#[use_type(HasUserType.User)]` and logs it. Its definition
//! therefore requires `<__Context__ as HasUserType>::User: LogValue`, which nothing bounds. rustc
//! reports `E0277` at the definition, naming the generated `__Context__`, and the tool passes it
//! through. The fix bounds the type, as `#[uses(HasUserType<User: LogValue>)]`, or logs it through
//! `Debug`.
//!
//! CGP error class: none yet; a log field whose value is not a `LogValue`.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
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
///Component marker for [`HasUserType`].
pub struct UserTypeProviderComponent;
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
impl<User, __Context__> UserTypeProvider<__Context__> for UseType<User> {
    type User = User;
}
impl<User, __Context__> IsProviderFor<UserTypeProviderComponent, __Context__, ()>
for UseType<User> {}
impl<__Provider__, User, __Context__> UserTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UserTypeProviderComponent, Type = User>,
{
    type User = User;
}
impl<
    __Provider__,
    User,
    __Context__,
> IsProviderFor<UserTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<__Context__, UserTypeProviderComponent, Type = User>,
{}
///The trait for the `greet_user` operation.
pub trait GreetUser: HasUserType {
    ///The `greet_user` operation.
    fn greet_user(&self, user: &<Self as HasUserType>::User);
}
impl<__Context__> GreetUser for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasUserType,
{
    fn greet_user(&self, user: &<Self as HasUserType>::User) {
        {
            static __CGP_LOG_SITE: LogSite = LogSite::new(
                "ui",
                "ui",
                "src/main.rs",
                26u32,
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
                        message: format_args!("greeting"),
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
