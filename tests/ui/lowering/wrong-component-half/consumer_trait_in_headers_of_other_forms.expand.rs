#![feature(prelude_import)]
//! Consumer traits in `#[cgp_impl]` headers that write them in other forms: by a path, with a
//! lifetime, with arguments, and through a macro of the program.
//!
//! Each header gets one `[CGP-E032]`, and the errors that follow from it are dropped, also where
//! the program's macro takes the trait's name as an argument, which then stands outside the impl.
//! The wrong key that `ShowByte` names in its attribute is a mistake of its own, so its error
//! stays.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod shop {
    use cgp::prelude::*;
    pub trait CanGreet {
        type Out;
        fn greet(&self) -> Self::Out;
    }
    impl<__Context__> CanGreet for __Context__
    where
        __Context__: Greeter<__Context__>,
    {
        type Out = <__Context__ as Greeter<__Context__>>::Out;
        fn greet(&self) -> Self::Out {
            <__Context__ as Greeter<__Context__>>::greet(self)
        }
    }
    ///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
    pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
        type Out;
        fn greet(__context__: &__Context__) -> Self::Out;
    }
    impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<GreeterComponent>
            + IsProviderFor<GreeterComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate: Greeter<__Context__>,
    {
        type Out = <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::Out;
        fn greet(__context__: &__Context__) -> Self::Out {
            <<__Provider__ as DelegateComponent<
                GreeterComponent,
            >>::Delegate as Greeter<__Context__>>::greet(__context__)
        }
    }
    ///Component marker for [`CanGreet`].
    pub struct GreeterComponent;
    impl<__Context__> Greeter<__Context__> for UseContext
    where
        __Context__: CanGreet,
    {
        type Out = <__Context__ as CanGreet>::Out;
        fn greet(__context__: &__Context__) -> Self::Out {
            <__Context__ as CanGreet>::greet(__context__)
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
    where
        __Context__: CanGreet,
    {}
    impl<__Context__, __Components__, __Path__> Greeter<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
    {
        type Out = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::Out;
        fn greet(__context__: &__Context__) -> Self::Out {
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
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
            + Greeter<__Context__>,
    {}
    pub trait CanRead<'a, T: 'a> {
        fn read(&self, from: &'a T);
    }
    impl<'a, __Context__, T: 'a> CanRead<'a, T> for __Context__
    where
        __Context__: Reader<'a, __Context__, T>,
    {
        fn read(&self, from: &'a T) {
            <__Context__ as Reader<'a, __Context__, T>>::read(self, from)
        }
    }
    ///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
    pub trait Reader<
        'a,
        __Context__,
        T: 'a,
    >: IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)> {
        fn read(__context__: &__Context__, from: &'a T);
    }
    impl<'a, __Provider__, __Context__, T: 'a> Reader<'a, __Context__, T>
    for __Provider__
    where
        __Provider__: DelegateComponent<ReaderComponent>
            + IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)>,
        <__Provider__ as DelegateComponent<
            ReaderComponent,
        >>::Delegate: Reader<'a, __Context__, T>,
    {
        fn read(__context__: &__Context__, from: &'a T) {
            <<__Provider__ as DelegateComponent<
                ReaderComponent,
            >>::Delegate as Reader<'a, __Context__, T>>::read(__context__, from)
        }
    }
    ///Component marker for [`CanRead`].
    pub struct ReaderComponent;
    impl<'a, __Context__, T: 'a> Reader<'a, __Context__, T> for UseContext
    where
        __Context__: CanRead<'a, T>,
    {
        fn read(__context__: &__Context__, from: &'a T) {
            <__Context__ as CanRead<'a, T>>::read(__context__, from)
        }
    }
    impl<
        'a,
        __Context__,
        T: 'a,
    > IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)> for UseContext
    where
        __Context__: CanRead<'a, T>,
    {}
    impl<'a, __Context__, T: 'a, __Components__, __Path__> Reader<'a, __Context__, T>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@T)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate: Reader<'a, __Context__, T>,
    {
        fn read(__context__: &__Context__, from: &'a T) {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@T)>>::Output,
            >>::Delegate as Reader<'a, __Context__, T>>::read(__context__, from)
        }
    }
    impl<
        'a,
        __Context__,
        T: 'a,
        __Components__,
        __Path__,
    > IsProviderFor<ReaderComponent, __Context__, (Life<'a>, T)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@T)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate: Reader<'a, __Context__, T>,
    {}
    pub trait CanShow<T> {
        fn show(&self, value: &T);
    }
    impl<__Context__, T> CanShow<T> for __Context__
    where
        __Context__: Shower<__Context__, T>,
    {
        fn show(&self, value: &T) {
            <__Context__ as Shower<__Context__, T>>::show(self, value)
        }
    }
    ///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
    pub trait Shower<__Context__, T>: IsProviderFor<ShowerComponent, __Context__, (T)> {
        fn show(__context__: &__Context__, value: &T);
    }
    impl<__Provider__, __Context__, T> Shower<__Context__, T> for __Provider__
    where
        __Provider__: DelegateComponent<ShowerComponent>
            + IsProviderFor<ShowerComponent, __Context__, (T)>,
        <__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate: Shower<__Context__, T>,
    {
        fn show(__context__: &__Context__, value: &T) {
            <<__Provider__ as DelegateComponent<
                ShowerComponent,
            >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
        }
    }
    ///Component marker for [`CanShow`].
    pub struct ShowerComponent;
    impl<__Context__, T> Shower<__Context__, T> for UseContext
    where
        __Context__: CanShow<T>,
    {
        fn show(__context__: &__Context__, value: &T) {
            <__Context__ as CanShow<T>>::show(__context__, value)
        }
    }
    impl<__Context__, T> IsProviderFor<ShowerComponent, __Context__, (T)> for UseContext
    where
        __Context__: CanShow<T>,
    {}
    impl<__Context__, T, __Components__, __Path__> Shower<__Context__, T>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@T)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate: Shower<__Context__, T>,
    {
        fn show(__context__: &__Context__, value: &T) {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@T)>>::Output,
            >>::Delegate as Shower<__Context__, T>>::show(__context__, value)
        }
    }
    impl<
        __Context__,
        T,
        __Components__,
        __Path__,
    > IsProviderFor<ShowerComponent, __Context__, (T)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@T)>,
        __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@T)>>::Output>,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@T)>>::Output,
        >>::Delegate: IsProviderFor<ShowerComponent, __Context__, (T)>
            + Shower<__Context__, T>,
    {}
    pub trait CanRun {
        fn run(&self);
    }
    impl<__Context__> CanRun for __Context__
    where
        __Context__: Runner<__Context__>,
    {
        fn run(&self) {
            <__Context__ as Runner<__Context__>>::run(self)
        }
    }
    ///Provider trait for [`CanRun`]. A provider imports this trait's component key, [`RunnerComponent`], beside it.
    pub trait Runner<__Context__>: IsProviderFor<RunnerComponent, __Context__, ()> {
        fn run(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Runner<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<RunnerComponent>
            + IsProviderFor<RunnerComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            RunnerComponent,
        >>::Delegate: Runner<__Context__>,
    {
        fn run(__context__: &__Context__) {
            <<__Provider__ as DelegateComponent<
                RunnerComponent,
            >>::Delegate as Runner<__Context__>>::run(__context__)
        }
    }
    ///Component marker for [`CanRun`].
    pub struct RunnerComponent;
    impl<__Context__> Runner<__Context__> for UseContext
    where
        __Context__: CanRun,
    {
        fn run(__context__: &__Context__) {
            <__Context__ as CanRun>::run(__context__)
        }
    }
    impl<__Context__> IsProviderFor<RunnerComponent, __Context__, ()> for UseContext
    where
        __Context__: CanRun,
    {}
    impl<__Context__, __Components__, __Path__> Runner<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<__Path__>>::Delegate: Runner<__Context__>,
    {
        fn run(__context__: &__Context__) {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Runner<__Context__>>::run(__context__)
        }
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<RunnerComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<RunnerComponent, __Context__, ()>
            + Runner<__Context__>,
    {}
}
use shop::{CanRead, CanRun, CanShow};
impl<__Context__> shop::CanGreet<__Context__> for GreetByte {
    type Out = u8;
    fn greet(__context__: &__Context__) -> Self::Out {
        1
    }
}
impl<__Context__> IsProviderFor<shop::CanGreetComponent, __Context__, ()> for GreetByte {}
///Provider `GreetByte` for [`CanGreet`](shop::CanGreet).
pub struct GreetByte;
impl<'a, __Context__, T: 'a> CanRead<'a, __Context__, T> for ReadNothing {
    fn read(__context__: &__Context__, _from: &'a T) {}
}
impl<'a, __Context__, T: 'a> IsProviderFor<CanReadComponent, __Context__, (Life<'a>, T)>
for ReadNothing {}
///Provider `ReadNothing` for [`CanRead`].
pub struct ReadNothing;
impl<__Context__, T> CanShow<__Context__, Vec<T>> for ShowList {
    fn show(__context__: &__Context__, _value: &Vec<T>) {}
}
impl<__Context__, T> IsProviderFor<CanShowComponent, __Context__, (Vec<T>)>
for ShowList {}
///Provider `ShowList` for [`CanShow`].
pub struct ShowList;
impl<__Context__> CanShow<__Context__, u8> for ShowByte {
    fn show(__context__: &__Context__, _value: &u8) {}
}
impl<__Context__> IsProviderFor<shop::CanShowKey, __Context__, (u8)> for ShowByte {}
///Provider `ShowByte` for [`CanShow`].
pub struct ShowByte;
macro_rules! run_with {
    ($provider:ident, $trait_name:path) => {
        #[cgp_impl(new $provider)] impl $trait_name { fn run(& self) {} }
    };
}
impl<__Context__> CanRun<__Context__> for RunByArgument {
    fn run(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanRunComponent, __Context__, ()> for RunByArgument {}
///Provider `RunByArgument` for [`CanRun`].
pub struct RunByArgument;
fn main() {}
