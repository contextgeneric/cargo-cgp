#![feature(prelude_import)]
//! Providers that change a field that their context does not give.
//!
//! An `#[implicit] count: &mut u32` needs `HasFieldMut`, which also has an impl for each type with
//! `DerefMut`. The cause is still the field, as for a read: `Lacking` has no field `count`,
//! `Underived` has it without the derive, and `Wrapper` dereferences to a struct without the
//! derive. `Unnamed` lacks the field behind an `Option<&mut String>`, and `Login` the one that a
//! getter on a request changes. `ReadOnly` gives the field through `Deref`, so it lacks `DerefMut`
//! alone, and the message says that.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::ops::{Deref, DerefMut};
use cgp::prelude::*;
pub trait CanCount {
    fn count(&mut self);
}
impl<__Context__> CanCount for __Context__
where
    __Context__: Counter<__Context__>,
{
    fn count(&mut self) {
        <__Context__ as Counter<__Context__>>::count(self)
    }
}
///Provider trait for [`CanCount`]. A provider imports this trait's component key, [`CounterComponent`], beside it.
pub trait Counter<__Context__>: IsProviderFor<CounterComponent, __Context__, ()> {
    fn count(__context__: &mut __Context__);
}
impl<__Provider__, __Context__> Counter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<CounterComponent>
        + IsProviderFor<CounterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        CounterComponent,
    >>::Delegate: Counter<__Context__>,
{
    fn count(__context__: &mut __Context__) {
        <<__Provider__ as DelegateComponent<
            CounterComponent,
        >>::Delegate as Counter<__Context__>>::count(__context__)
    }
}
///Component marker for [`CanCount`].
pub struct CounterComponent;
impl<__Context__> Counter<__Context__> for UseContext
where
    __Context__: CanCount,
{
    fn count(__context__: &mut __Context__) {
        <__Context__ as CanCount>::count(__context__)
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for UseContext
where
    __Context__: CanCount,
{}
impl<__Context__, __Components__, __Path__> Counter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Counter<__Context__>,
{
    fn count(__context__: &mut __Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Counter<__Context__>>::count(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CounterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CounterComponent, __Context__, ()>
        + Counter<__Context__>,
{}
impl<__Context__> Counter<__Context__> for CountUp
where
    __Context__: HasFieldMut<Symbol!("count"), Value = u32>,
{
    fn count(__context__: &mut __Context__) {
        let count: &mut u32 = HasFieldMut::get_field_mut(
            __context__,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count += 1;
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for CountUp
where
    __Context__: HasFieldMut<Symbol!("count"), Value = u32>,
{}
///Provider `CountUp` for [`Counter`].
pub struct CountUp;
impl<__Context__> Counter<__Context__> for ClearNickname
where
    __Context__: HasFieldMut<Symbol!("nickname"), Value = Option<String>>,
{
    fn count(__context__: &mut __Context__) {
        let nickname: Option<&mut String> = ::core::option::Option::as_mut(
            HasFieldMut::get_field_mut(
                __context__,
                ::core::marker::PhantomData::<Symbol!("nickname")>,
            ),
        );
        if let Some(nickname) = nickname {
            nickname.clear();
        }
    }
}
impl<__Context__> IsProviderFor<CounterComponent, __Context__, ()> for ClearNickname
where
    __Context__: HasFieldMut<Symbol!("nickname"), Value = Option<String>>,
{}
///Provider `ClearNickname` for [`Counter`].
pub struct ClearNickname;
pub trait HasUserMut {
    fn user(&mut self) -> &mut String;
}
impl<__Context__> HasUserMut for __Context__
where
    __Context__: HasFieldMut<Symbol!("user"), Value = String>,
{
    fn user(&mut self) -> &mut String {
        HasFieldMut::get_field_mut(self, ::core::marker::PhantomData::<Symbol!("user")>)
    }
}
pub trait CanClean<Request> {
    fn clean(&self, request: &mut Request);
}
impl<__Context__, Request> CanClean<Request> for __Context__
where
    __Context__: RequestCleaner<__Context__, Request>,
{
    fn clean(&self, request: &mut Request) {
        <__Context__ as RequestCleaner<__Context__, Request>>::clean(self, request)
    }
}
///Provider trait for [`CanClean`]. A provider imports this trait's component key, [`RequestCleanerComponent`], beside it.
pub trait RequestCleaner<
    __Context__,
    Request,
>: IsProviderFor<RequestCleanerComponent, __Context__, (Request)> {
    fn clean(__context__: &__Context__, request: &mut Request);
}
impl<__Provider__, __Context__, Request> RequestCleaner<__Context__, Request>
for __Provider__
where
    __Provider__: DelegateComponent<RequestCleanerComponent>
        + IsProviderFor<RequestCleanerComponent, __Context__, (Request)>,
    <__Provider__ as DelegateComponent<
        RequestCleanerComponent,
    >>::Delegate: RequestCleaner<__Context__, Request>,
{
    fn clean(__context__: &__Context__, request: &mut Request) {
        <<__Provider__ as DelegateComponent<
            RequestCleanerComponent,
        >>::Delegate as RequestCleaner<
            __Context__,
            Request,
        >>::clean(__context__, request)
    }
}
///Component marker for [`CanClean`].
pub struct RequestCleanerComponent;
impl<__Context__, Request> RequestCleaner<__Context__, Request> for UseContext
where
    __Context__: CanClean<Request>,
{
    fn clean(__context__: &__Context__, request: &mut Request) {
        <__Context__ as CanClean<Request>>::clean(__context__, request)
    }
}
impl<__Context__, Request> IsProviderFor<RequestCleanerComponent, __Context__, (Request)>
for UseContext
where
    __Context__: CanClean<Request>,
{}
impl<__Context__, Request, __Components__, __Path__> RequestCleaner<__Context__, Request>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: RequestCleaner<__Context__, Request>,
{
    fn clean(__context__: &__Context__, request: &mut Request) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Request)>>::Output,
        >>::Delegate as RequestCleaner<
            __Context__,
            Request,
        >>::clean(__context__, request)
    }
}
impl<
    __Context__,
    Request,
    __Components__,
    __Path__,
> IsProviderFor<RequestCleanerComponent, __Context__, (Request)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Request)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Request)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Request)>>::Output,
    >>::Delegate: IsProviderFor<RequestCleanerComponent, __Context__, (Request)>
        + RequestCleaner<__Context__, Request>,
{}
impl<__Context__, Request: HasUserMut> RequestCleaner<__Context__, Request>
for CleanUser {
    fn clean(__context__: &__Context__, request: &mut Request) {
        request.user().clear();
    }
}
impl<
    __Context__,
    Request: HasUserMut,
> IsProviderFor<RequestCleanerComponent, __Context__, (Request)> for CleanUser {}
///Provider `CleanUser` for [`RequestCleaner`].
pub struct CleanUser;
pub struct Lacking {
    pub name: String,
}
impl HasField<Symbol!("name")> for Lacking {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Lacking {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub struct Underived {
    pub count: u32,
}
pub struct Inner {
    pub count: u32,
}
pub struct Wrapper {
    pub inner: Inner,
}
impl Deref for Wrapper {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.inner
    }
}
impl DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Inner {
        &mut self.inner
    }
}
pub struct Unnamed {
    pub name: String,
}
impl HasField<Symbol!("name")> for Unnamed {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Unnamed {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub struct Stats {
    pub count: u32,
}
impl HasField<Symbol!("count")> for Stats {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &Self::Value {
        &self.count
    }
}
impl HasFieldMut<Symbol!("count")> for Stats {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("count")>,
    ) -> &mut Self::Value {
        &mut self.count
    }
}
pub struct ReadOnly {
    pub stats: Stats,
}
impl Deref for ReadOnly {
    type Target = Stats;
    fn deref(&self) -> &Stats {
        &self.stats
    }
}
pub struct Login {
    pub password: String,
}
impl HasField<Symbol!("password")> for Login {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("password")>,
    ) -> &Self::Value {
        &self.password
    }
}
impl HasFieldMut<Symbol!("password")> for Login {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("password")>,
    ) -> &mut Self::Value {
        &mut self.password
    }
}
pub struct App;
impl DelegateComponent<CounterComponent> for Lacking {
    type Delegate = CountUp;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CounterComponent, __Context__, __Params__> for Lacking
where
    CountUp: IsProviderFor<CounterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<CounterComponent> for Underived {
    type Delegate = CountUp;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CounterComponent, __Context__, __Params__> for Underived
where
    CountUp: IsProviderFor<CounterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<CounterComponent> for Wrapper {
    type Delegate = CountUp;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CounterComponent, __Context__, __Params__> for Wrapper
where
    CountUp: IsProviderFor<CounterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<CounterComponent> for Unnamed {
    type Delegate = ClearNickname;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CounterComponent, __Context__, __Params__> for Unnamed
where
    ClearNickname: IsProviderFor<CounterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<CounterComponent> for ReadOnly {
    type Delegate = CountUp;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<CounterComponent, __Context__, __Params__> for ReadOnly
where
    CountUp: IsProviderFor<CounterComponent, __Context__, __Params__>,
{}
impl DelegateComponent<RequestCleanerComponent> for App {
    type Delegate = CleanUser;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<RequestCleanerComponent, __Context__, __Params__> for App
where
    CleanUser: IsProviderFor<RequestCleanerComponent, __Context__, __Params__>,
{}
trait __CheckLacking<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckLacking<CounterComponent, ()> for Lacking {}
trait __CheckUnderived<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckUnderived<CounterComponent, ()> for Underived {}
trait __CheckWrapper<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckWrapper<CounterComponent, ()> for Wrapper {}
trait __CheckUnnamed<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckUnnamed<CounterComponent, ()> for Unnamed {}
trait __CheckReadOnly<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckReadOnly<CounterComponent, ()> for ReadOnly {}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<RequestCleanerComponent, Login> for App {}
fn main() {}
