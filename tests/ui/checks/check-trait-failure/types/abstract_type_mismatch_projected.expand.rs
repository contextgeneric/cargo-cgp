#![feature(prelude_import)]
//! An abstract type a provider pins to a *projection* through another
//! abstract type, which the context binds to something else.
//!
//! The sibling [`abstract_type_mismatch`](abstract_type_mismatch.rs) pins the concrete
//! case, where a provider pins `Scalar` to `f64` and the context wires `UseType<u32>`.
//! Here the pin's right-hand side is `Tx<Db>` (a type projecting through the abstract
//! `Db` the same context wires), so the requirement the provider states is
//! `Tx<<App as HasDbType>::Db>` rather than a constant, and the two things in conflict
//! are both the context's own wiring decisions.
//!
//! The pin grounds an alias *nested inside* its right-hand side, so this fixture is the mismatch
//! counterpart of [`ok/use_type_pin_nested_alias`](../../../ok/use_type_pin_nested_alias.rs). It
//! pins the dual rendering on the `[CGP-E005]` header and the `[CGP-E116]` leaf: the required type
//! appears as the projection the provider wrote, followed by what it reduces to, on the same rule
//! the field leaf uses: the projection names the wiring to change, and the reduction is the form
//! the reader compares against. A pin to a concrete type normalizes to itself and gets no
//! parenthetical, which the sibling fixture pins.
//!
//! See cgp-knowledge-base/cgp/errors/checks/check-trait-failure.md and
//! cgp-knowledge-base/cargo-cgp/error-code.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Database: Sized {
    type Row;
}
pub struct Tx<Db>(pub core::marker::PhantomData<Db>);
pub struct Postgres;
impl Database for Postgres {
    type Row = String;
}
pub struct Sqlite;
impl Database for Sqlite {
    type Row = String;
}
pub trait HasDbType {
    type Db: Database;
}
impl<__Context__> HasDbType for __Context__
where
    __Context__: DbTypeProvider<__Context__>,
{
    type Db = <__Context__ as DbTypeProvider<__Context__>>::Db;
}
///Provider trait for [`HasDbType`]. A provider imports this trait's component key, [`DbTypeProviderComponent`], beside it.
pub trait DbTypeProvider<
    __Context__,
>: IsProviderFor<DbTypeProviderComponent, __Context__, ()> {
    type Db: Database;
}
impl<__Provider__, __Context__> DbTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<DbTypeProviderComponent>
        + IsProviderFor<DbTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        DbTypeProviderComponent,
    >>::Delegate: DbTypeProvider<__Context__>,
{
    type Db = <<__Provider__ as DelegateComponent<
        DbTypeProviderComponent,
    >>::Delegate as DbTypeProvider<__Context__>>::Db;
}
mod __has_db_type {
    ///Component marker for [`HasDbType`](super::HasDbType).
    pub struct DbTypeProviderComponent;
    ///The short name of the key of [`HasDbType`](super::HasDbType), for a `type` statement.
    pub mod db_type_provider {
        ///The short name of [`DbTypeProviderComponent`](super::DbTypeProviderComponent), for a `type` statement.
        pub type Db = super::DbTypeProviderComponent;
    }
}
pub use __has_db_type::DbTypeProviderComponent;
pub use __has_db_type::db_type_provider;
impl IsTypeComponent for db_type_provider::Db {}
impl<__Context__> DbTypeProvider<__Context__> for UseContext
where
    __Context__: HasDbType,
{
    type Db = <__Context__ as HasDbType>::Db;
}
impl<__Context__> IsProviderFor<DbTypeProviderComponent, __Context__, ()> for UseContext
where
    __Context__: HasDbType,
{}
impl<__Context__, __Components__, __Path__> DbTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: DbTypeProvider<__Context__>,
{
    type Db = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as DbTypeProvider<__Context__>>::Db;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<DbTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<DbTypeProviderComponent, __Context__, ()>
        + DbTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> DbTypeProvider<__Context__> for UseType<__Type__>
where
    __Type__: Database,
{
    type Db = __Type__;
}
impl<__Type__, __Context__> IsProviderFor<DbTypeProviderComponent, __Context__, ()>
for UseType<__Type__>
where
    __Type__: Database,
{}
impl<__Provider__, __Type__, __Context__> DbTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Type__: Database,
    __Provider__: TypeProvider<__Context__, DbTypeProviderComponent, Type = __Type__>,
{
    type Db = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<DbTypeProviderComponent, __Context__, ()> for WithProvider<__Provider__>
where
    __Type__: Database,
    __Provider__: TypeProvider<__Context__, DbTypeProviderComponent, Type = __Type__>,
{}
pub trait HasTransactionType {
    type Transaction;
}
impl<__Context__> HasTransactionType for __Context__
where
    __Context__: TransactionTypeProvider<__Context__>,
{
    type Transaction = <__Context__ as TransactionTypeProvider<
        __Context__,
    >>::Transaction;
}
///Provider trait for [`HasTransactionType`]. A provider imports this trait's component key, [`TransactionTypeProviderComponent`], beside it.
pub trait TransactionTypeProvider<
    __Context__,
>: IsProviderFor<TransactionTypeProviderComponent, __Context__, ()> {
    type Transaction;
}
impl<__Provider__, __Context__> TransactionTypeProvider<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<TransactionTypeProviderComponent>
        + IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        TransactionTypeProviderComponent,
    >>::Delegate: TransactionTypeProvider<__Context__>,
{
    type Transaction = <<__Provider__ as DelegateComponent<
        TransactionTypeProviderComponent,
    >>::Delegate as TransactionTypeProvider<__Context__>>::Transaction;
}
mod __has_transaction_type {
    ///Component marker for [`HasTransactionType`](super::HasTransactionType).
    pub struct TransactionTypeProviderComponent;
    ///The short name of the key of [`HasTransactionType`](super::HasTransactionType), for a `type` statement.
    pub mod transaction_type_provider {
        ///The short name of [`TransactionTypeProviderComponent`](super::TransactionTypeProviderComponent), for a `type` statement.
        pub type Transaction = super::TransactionTypeProviderComponent;
    }
}
pub use __has_transaction_type::TransactionTypeProviderComponent;
pub use __has_transaction_type::transaction_type_provider;
impl IsTypeComponent for transaction_type_provider::Transaction {}
impl<__Context__> TransactionTypeProvider<__Context__> for UseContext
where
    __Context__: HasTransactionType,
{
    type Transaction = <__Context__ as HasTransactionType>::Transaction;
}
impl<__Context__> IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>
for UseContext
where
    __Context__: HasTransactionType,
{}
impl<__Context__, __Components__, __Path__> TransactionTypeProvider<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: TransactionTypeProvider<__Context__>,
{
    type Transaction = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as TransactionTypeProvider<__Context__>>::Transaction;
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>
        + TransactionTypeProvider<__Context__>,
{}
impl<__Type__, __Context__> TransactionTypeProvider<__Context__> for UseType<__Type__> {
    type Transaction = __Type__;
}
impl<
    __Type__,
    __Context__,
> IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>
for UseType<__Type__> {}
impl<__Provider__, __Type__, __Context__> TransactionTypeProvider<__Context__>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        TransactionTypeProviderComponent,
        Type = __Type__,
    >,
{
    type Transaction = __Type__;
}
impl<
    __Provider__,
    __Type__,
    __Context__,
> IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>
for WithProvider<__Provider__>
where
    __Provider__: TypeProvider<
        __Context__,
        TransactionTypeProviderComponent,
        Type = __Type__,
    >,
{}
pub trait CanNameTransaction: HasTransactionType {
    fn name_transaction(
        &self,
        transaction: <Self as HasTransactionType>::Transaction,
    ) -> &'static str;
}
impl<__Context__> CanNameTransaction for __Context__
where
    __Context__: HasTransactionType,
    __Context__: TransactionNamer<__Context__>,
{
    fn name_transaction(
        &self,
        transaction: <Self as HasTransactionType>::Transaction,
    ) -> &'static str {
        <__Context__ as TransactionNamer<
            __Context__,
        >>::name_transaction(self, transaction)
    }
}
///Provider trait for [`CanNameTransaction`]. A provider imports this trait's component key, [`TransactionNamerComponent`], beside it.
pub trait TransactionNamer<
    __Context__,
>: IsProviderFor<TransactionNamerComponent, __Context__, ()>
where
    __Context__: HasTransactionType,
{
    fn name_transaction(
        __context__: &__Context__,
        transaction: <__Context__ as HasTransactionType>::Transaction,
    ) -> &'static str;
}
impl<__Provider__, __Context__> TransactionNamer<__Context__> for __Provider__
where
    __Context__: HasTransactionType,
    __Provider__: DelegateComponent<TransactionNamerComponent>
        + IsProviderFor<TransactionNamerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        TransactionNamerComponent,
    >>::Delegate: TransactionNamer<__Context__>,
{
    fn name_transaction(
        __context__: &__Context__,
        transaction: <__Context__ as HasTransactionType>::Transaction,
    ) -> &'static str {
        <<__Provider__ as DelegateComponent<
            TransactionNamerComponent,
        >>::Delegate as TransactionNamer<
            __Context__,
        >>::name_transaction(__context__, transaction)
    }
}
///Component marker for [`CanNameTransaction`].
pub struct TransactionNamerComponent;
impl<__Context__> TransactionNamer<__Context__> for UseContext
where
    __Context__: HasTransactionType,
    __Context__: CanNameTransaction,
{
    fn name_transaction(
        __context__: &__Context__,
        transaction: <__Context__ as HasTransactionType>::Transaction,
    ) -> &'static str {
        <__Context__ as CanNameTransaction>::name_transaction(__context__, transaction)
    }
}
impl<__Context__> IsProviderFor<TransactionNamerComponent, __Context__, ()>
for UseContext
where
    __Context__: HasTransactionType,
    __Context__: CanNameTransaction,
{}
impl<__Context__, __Components__, __Path__> TransactionNamer<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasTransactionType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: TransactionNamer<__Context__>,
{
    fn name_transaction(
        __context__: &__Context__,
        transaction: <__Context__ as HasTransactionType>::Transaction,
    ) -> &'static str {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as TransactionNamer<
            __Context__,
        >>::name_transaction(__context__, transaction)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<TransactionNamerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasTransactionType,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<TransactionNamerComponent, __Context__, ()>
        + TransactionNamer<__Context__>,
{}
impl<__Context__> TransactionNamer<__Context__> for NamePooledTransaction
where
    __Context__: HasDbType,
    __Context__: HasTransactionType<Transaction = Tx<<__Context__ as HasDbType>::Db>>,
{
    fn name_transaction(
        __context__: &__Context__,
        transaction: <__Context__ as HasTransactionType>::Transaction,
    ) -> &'static str {
        let _ = transaction;
        "pooled"
    }
}
impl<__Context__> IsProviderFor<TransactionNamerComponent, __Context__, ()>
for NamePooledTransaction
where
    __Context__: HasDbType,
    __Context__: HasTransactionType<Transaction = Tx<<__Context__ as HasDbType>::Db>>,
{}
///Provider `NamePooledTransaction` for [`TransactionNamer`].
pub struct NamePooledTransaction;
pub struct App;
impl DelegateComponent<DbTypeProviderComponent> for App {
    type Delegate = UseType<Postgres>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<DbTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<Postgres>: IsProviderFor<DbTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<TransactionTypeProviderComponent> for App {
    type Delegate = UseType<Tx<Sqlite>>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<TransactionTypeProviderComponent, __Context__, __Params__> for App
where
    UseType<
        Tx<Sqlite>,
    >: IsProviderFor<TransactionTypeProviderComponent, __Context__, __Params__>,
{}
impl DelegateComponent<TransactionNamerComponent> for App {
    type Delegate = NamePooledTransaction;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<TransactionNamerComponent, __Context__, __Params__> for App
where
    NamePooledTransaction: IsProviderFor<
        TransactionNamerComponent,
        __Context__,
        __Params__,
    >,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<TransactionNamerComponent, ()> for App {}
fn main() {}
