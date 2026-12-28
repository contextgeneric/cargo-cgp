#![feature(prelude_import)]
//! Provider headers whose derived name resolves to nothing, for a key with parameters and for a
//! trait that a module re-exports under another name.
//!
//! The keys of `AreaCalculator` and `Reader` take parameters, a lifetime among them, and no module
//! here imports either key. The `help` names the key by its path, with the arguments that the
//! header writes. `facade` re-exports `Greeter` as `Welcomer`, so rustc looks for
//! `WelcomerComponent` in that module. The name is wrong wherever it is looked up, so this too is
//! `[CGP-E070]`, and not a key that the module lacks.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod components {
    use cgp::prelude::*;
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }
    impl<__Context__, Shape> CanCalculateArea<Shape> for __Context__
    where
        __Context__: AreaCalculator<__Context__, Shape>,
    {
        fn area(&self, shape: &Shape) -> f64 {
            <__Context__ as AreaCalculator<__Context__, Shape>>::area(self, shape)
        }
    }
    ///Provider trait for [`CanCalculateArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
    pub trait AreaCalculator<
        __Context__,
        Shape,
    >: IsProviderFor<AreaCalculatorComponent<Shape>, __Context__, (Shape)> {
        fn area(__context__: &__Context__, shape: &Shape) -> f64;
    }
    impl<__Provider__, __Context__, Shape> AreaCalculator<__Context__, Shape>
    for __Provider__
    where
        __Provider__: DelegateComponent<AreaCalculatorComponent<Shape>>
            + IsProviderFor<AreaCalculatorComponent<Shape>, __Context__, (Shape)>,
        <__Provider__ as DelegateComponent<
            AreaCalculatorComponent<Shape>,
        >>::Delegate: AreaCalculator<__Context__, Shape>,
    {
        fn area(__context__: &__Context__, shape: &Shape) -> f64 {
            <<__Provider__ as DelegateComponent<
                AreaCalculatorComponent<Shape>,
            >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
        }
    }
    ///Component marker for [`CanCalculateArea`].
    pub struct AreaCalculatorComponent<Shape>(pub ::core::marker::PhantomData<Shape>);
    impl<__Context__, Shape> AreaCalculator<__Context__, Shape> for UseContext
    where
        __Context__: CanCalculateArea<Shape>,
    {
        fn area(__context__: &__Context__, shape: &Shape) -> f64 {
            <__Context__ as CanCalculateArea<Shape>>::area(__context__, shape)
        }
    }
    impl<
        __Context__,
        Shape,
    > IsProviderFor<AreaCalculatorComponent<Shape>, __Context__, (Shape)> for UseContext
    where
        __Context__: CanCalculateArea<Shape>,
    {}
    impl<__Context__, Shape, __Components__, __Path__> AreaCalculator<__Context__, Shape>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Shape)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate: AreaCalculator<__Context__, Shape>,
    {
        fn area(__context__: &__Context__, shape: &Shape) -> f64 {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
            >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
        }
    }
    impl<
        __Context__,
        Shape,
        __Components__,
        __Path__,
    > IsProviderFor<AreaCalculatorComponent<Shape>, __Context__, (Shape)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Shape)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate: IsProviderFor<AreaCalculatorComponent<Shape>, __Context__, (Shape)>
            + AreaCalculator<__Context__, Shape>,
    {}
    pub trait CanRead<'a, Source> {
        fn read(&self, source: &'a Source) -> &'a str;
    }
    impl<'a, __Context__, Source> CanRead<'a, Source> for __Context__
    where
        __Context__: Reader<'a, __Context__, Source>,
    {
        fn read(&self, source: &'a Source) -> &'a str {
            <__Context__ as Reader<'a, __Context__, Source>>::read(self, source)
        }
    }
    ///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderKey`], beside it.
    pub trait Reader<
        'a,
        __Context__,
        Source,
    >: IsProviderFor<ReaderKey<'a, Source>, __Context__, (Life<'a>, Source)> {
        fn read(__context__: &__Context__, source: &'a Source) -> &'a str;
    }
    impl<'a, __Provider__, __Context__, Source> Reader<'a, __Context__, Source>
    for __Provider__
    where
        __Provider__: DelegateComponent<ReaderKey<'a, Source>>
            + IsProviderFor<ReaderKey<'a, Source>, __Context__, (Life<'a>, Source)>,
        <__Provider__ as DelegateComponent<
            ReaderKey<'a, Source>,
        >>::Delegate: Reader<'a, __Context__, Source>,
    {
        fn read(__context__: &__Context__, source: &'a Source) -> &'a str {
            <<__Provider__ as DelegateComponent<
                ReaderKey<'a, Source>,
            >>::Delegate as Reader<'a, __Context__, Source>>::read(__context__, source)
        }
    }
    ///Component marker for [`CanRead`].
    pub struct ReaderKey<'a, Source>(
        pub ::core::marker::PhantomData<(Life<'a>, Source)>,
    );
    impl<'a, __Context__, Source> Reader<'a, __Context__, Source> for UseContext
    where
        __Context__: CanRead<'a, Source>,
    {
        fn read(__context__: &__Context__, source: &'a Source) -> &'a str {
            <__Context__ as CanRead<'a, Source>>::read(__context__, source)
        }
    }
    impl<
        'a,
        __Context__,
        Source,
    > IsProviderFor<ReaderKey<'a, Source>, __Context__, (Life<'a>, Source)>
    for UseContext
    where
        __Context__: CanRead<'a, Source>,
    {}
    impl<
        'a,
        __Context__,
        Source,
        __Components__,
        __Path__,
    > Reader<'a, __Context__, Source> for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Source)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Source)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Source)>>::Output,
        >>::Delegate: Reader<'a, __Context__, Source>,
    {
        fn read(__context__: &__Context__, source: &'a Source) -> &'a str {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@Source)>>::Output,
            >>::Delegate as Reader<'a, __Context__, Source>>::read(__context__, source)
        }
    }
    impl<
        'a,
        __Context__,
        Source,
        __Components__,
        __Path__,
    > IsProviderFor<ReaderKey<'a, Source>, __Context__, (Life<'a>, Source)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Source)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Source)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Source)>>::Output,
        >>::Delegate: Reader<'a, __Context__, Source>,
    {}
    pub trait CanGreet {
        fn greet(&self);
    }
    impl<__Context__> CanGreet for __Context__
    where
        __Context__: Greeter<__Context__>,
    {
        fn greet(&self) {
            <__Context__ as Greeter<__Context__>>::greet(self)
        }
    }
    ///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
    pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
        fn greet(__context__: &__Context__);
    }
    impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<GreeterComponent>
            + IsProviderFor<GreeterComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate: Greeter<__Context__>,
    {
        fn greet(__context__: &__Context__) {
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
        fn greet(__context__: &__Context__) {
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
        fn greet(__context__: &__Context__) {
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
}
pub mod facade {
    pub use crate::components::Greeter as Welcomer;
}
pub mod type_parameter {
    use cgp::prelude::*;
    use crate::components::AreaCalculator;
    pub struct Square;
    impl<__Context__> AreaCalculator<__Context__, Square> for SquareArea {
        fn area(__context__: &__Context__, _shape: &Square) -> f64 {
            1.0
        }
    }
    impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, (Square)>
    for SquareArea {}
    ///Provider `SquareArea` for [`AreaCalculator`].
    pub struct SquareArea;
}
pub mod lifetime_parameter {
    use cgp::prelude::*;
    use crate::components::Reader;
    pub struct Text;
    impl<'a, __Context__> Reader<'a, __Context__, Text> for ReadText {
        fn read(__context__: &__Context__, _source: &'a Text) -> &'a str {
            ""
        }
    }
    impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>, Text)>
    for ReadText {}
    ///Provider `ReadText` for [`Reader`].
    pub struct ReadText;
}
pub mod through_facade {
    use cgp::prelude::*;
    impl<__Context__> crate::facade::Welcomer<__Context__> for GreetHello {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__> IsProviderFor<crate::facade::WelcomerComponent, __Context__, ()>
    for GreetHello {}
    ///Provider `GreetHello` for [`Welcomer`](crate::facade::Welcomer).
    pub struct GreetHello;
}
fn main() {}
