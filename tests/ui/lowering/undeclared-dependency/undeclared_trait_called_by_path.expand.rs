#![feature(prelude_import)]
//! `#[cgp_fn]` bodies that call an undeclared trait as `Self::method(self, …)`, or with arguments
//! of different kinds.
//!
//! The tool reports `[CGP-E030]` for each one, and writes a type of another module by its own name,
//! `Circle`. In the path form, the written `self` is the receiver, so the help reads the type of
//! `1_u32`. The help asks for the type in place of `T` when the argument is a parameter of the
//! function or the context itself. The bounds `CanFormatPair<Shape>` and
//! `for<'a> CanFormatPair<&'a Self>` then compile.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `get_count` operation.
pub trait GetCount {
    ///The `get_count` operation.
    fn get_count(&self) -> u64;
}
impl<__Context__> GetCount for __Context__
where
    Self: HasField<Symbol!("count"), Value = u64>,
{
    fn get_count(&self) -> u64 {
        let count: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
pub trait CanFormatPair<T> {
    fn format_pair(&self, value: T) -> String;
}
impl<__Context__, T> CanFormatPair<T> for __Context__
where
    __Context__: PairFormatter<__Context__, T>,
{
    fn format_pair(&self, value: T) -> String {
        <__Context__ as PairFormatter<__Context__, T>>::format_pair(self, value)
    }
}
///Provider trait for [`CanFormatPair`]. A provider imports this trait's component key, [`PairFormatterComponent`], beside it.
pub trait PairFormatter<
    __Context__,
    T,
>: IsProviderFor<PairFormatterComponent, __Context__, (T)> {
    fn format_pair(__context__: &__Context__, value: T) -> String;
}
impl<__Provider__, __Context__, T> PairFormatter<__Context__, T> for __Provider__
where
    __Provider__: DelegateComponent<PairFormatterComponent>
        + IsProviderFor<PairFormatterComponent, __Context__, (T)>,
    <__Provider__ as DelegateComponent<
        PairFormatterComponent,
    >>::Delegate: PairFormatter<__Context__, T>,
{
    fn format_pair(__context__: &__Context__, value: T) -> String {
        <<__Provider__ as DelegateComponent<
            PairFormatterComponent,
        >>::Delegate as PairFormatter<__Context__, T>>::format_pair(__context__, value)
    }
}
///Component marker for [`CanFormatPair`].
pub struct PairFormatterComponent;
impl<__Context__, T> PairFormatter<__Context__, T> for UseContext
where
    __Context__: CanFormatPair<T>,
{
    fn format_pair(__context__: &__Context__, value: T) -> String {
        <__Context__ as CanFormatPair<T>>::format_pair(__context__, value)
    }
}
impl<__Context__, T> IsProviderFor<PairFormatterComponent, __Context__, (T)>
for UseContext
where
    __Context__: CanFormatPair<T>,
{}
impl<__Context__, T, __Components__, __Path__> PairFormatter<__Context__, T>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: PairFormatter<__Context__, T>,
{
    fn format_pair(__context__: &__Context__, value: T) -> String {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate as PairFormatter<__Context__, T>>::format_pair(__context__, value)
    }
}
impl<
    __Context__,
    T,
    __Components__,
    __Path__,
> IsProviderFor<PairFormatterComponent, __Context__, (T)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@T)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@T)>>::Output,
    >>::Delegate: IsProviderFor<PairFormatterComponent, __Context__, (T)>
        + PairFormatter<__Context__, T>,
{}
///The trait for the `by_path` operation.
pub trait ByPath {
    ///The `by_path` operation.
    fn by_path(&self) -> u64;
}
impl<__Context__> ByPath for __Context__ {
    fn by_path(&self) -> u64 {
        Self::get_count(self)
    }
}
///The trait for the `pair_by_path` operation.
pub trait PairByPath {
    ///The `pair_by_path` operation.
    fn pair_by_path(&self) -> String;
}
impl<__Context__> PairByPath for __Context__ {
    fn pair_by_path(&self) -> String {
        Self::format_pair(self, 1_u32)
    }
}
pub mod shapes {
    pub struct Circle;
}
///The trait for the `pair_of_circle` operation.
pub trait PairOfCircle {
    ///The `pair_of_circle` operation.
    fn pair_of_circle(&self) -> String;
}
impl<__Context__> PairOfCircle for __Context__ {
    fn pair_of_circle(&self) -> String {
        self.format_pair(shapes::Circle)
    }
}
///The trait for the `pair_of_param` operation.
pub trait PairOfParam<Shape> {
    ///The `pair_of_param` operation.
    fn pair_of_param(&self, shape: Shape) -> String;
}
impl<__Context__, Shape> PairOfParam<Shape> for __Context__ {
    fn pair_of_param(&self, shape: Shape) -> String {
        self.format_pair(shape)
    }
}
///The trait for the `pair_of_self` operation.
pub trait PairOfSelf {
    ///The `pair_of_self` operation.
    fn pair_of_self(&self) -> String;
}
impl<__Context__> PairOfSelf for __Context__ {
    fn pair_of_self(&self) -> String {
        self.format_pair(self)
    }
}
fn main() {}
