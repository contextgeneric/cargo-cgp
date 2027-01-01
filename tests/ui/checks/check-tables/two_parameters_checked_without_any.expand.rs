#![feature(prelude_import)]
//! Check entries that name no parameters, for components whose parameters cannot be `()`.
//!
//! Such a check uses the unit parameters `()`. They can be a single type parameter, and never two
//! parameters or a lifetime. Each provider serves every parameter, so the tool has none to offer.
//! Each context is in a module of its own: one binds an abstract type, two wire a provider, one
//! opens the component, and one wires nothing. The last one binds a type with one parameter, whose
//! check at `()` is valid, and fails for a missing bound.
//!
//! CGP error class: mistake in a check table (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-tables.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod shop {
    use cgp::prelude::*;
    pub trait HasPairType<First, Second> {
        type Pair;
    }
    impl<__Context__, First, Second> HasPairType<First, Second> for __Context__
    where
        __Context__: PairTypeProvider<__Context__, First, Second>,
    {
        type Pair = <__Context__ as PairTypeProvider<__Context__, First, Second>>::Pair;
    }
    ///Provider trait for [`HasPairType`]. A provider imports this trait's component key, [`PairTypeProviderComponent`], beside it.
    pub trait PairTypeProvider<
        __Context__,
        First,
        Second,
    >: IsProviderFor<PairTypeProviderComponent, __Context__, (First, Second)> {
        type Pair;
    }
    impl<
        __Provider__,
        __Context__,
        First,
        Second,
    > PairTypeProvider<__Context__, First, Second> for __Provider__
    where
        __Provider__: DelegateComponent<PairTypeProviderComponent>
            + IsProviderFor<PairTypeProviderComponent, __Context__, (First, Second)>,
        <__Provider__ as DelegateComponent<
            PairTypeProviderComponent,
        >>::Delegate: PairTypeProvider<__Context__, First, Second>,
    {
        type Pair = <<__Provider__ as DelegateComponent<
            PairTypeProviderComponent,
        >>::Delegate as PairTypeProvider<__Context__, First, Second>>::Pair;
    }
    mod __has_pair_type {
        ///Component marker for [`HasPairType`](super::HasPairType).
        pub struct PairTypeProviderComponent;
        ///The short name of the key of [`HasPairType`](super::HasPairType), for a `type` statement.
        pub mod pair_type_provider {
            ///The short name of [`PairTypeProviderComponent`](super::PairTypeProviderComponent), for a `type` statement.
            pub type Pair = super::PairTypeProviderComponent;
        }
    }
    pub use __has_pair_type::PairTypeProviderComponent;
    pub use __has_pair_type::pair_type_provider;
    impl IsTypeComponent for pair_type_provider::Pair {}
    impl<__Context__, First, Second> PairTypeProvider<__Context__, First, Second>
    for UseContext
    where
        __Context__: HasPairType<First, Second>,
    {
        type Pair = <__Context__ as HasPairType<First, Second>>::Pair;
    }
    impl<
        __Context__,
        First,
        Second,
    > IsProviderFor<PairTypeProviderComponent, __Context__, (First, Second)>
    for UseContext
    where
        __Context__: HasPairType<First, Second>,
    {}
    impl<
        __Context__,
        First,
        Second,
        __Components__,
        __Path__,
    > PairTypeProvider<__Context__, First, Second>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@First.Second)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >>::Delegate: PairTypeProvider<__Context__, First, Second>,
    {
        type Pair = <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >>::Delegate as PairTypeProvider<__Context__, First, Second>>::Pair;
    }
    impl<
        __Context__,
        First,
        Second,
        __Components__,
        __Path__,
    > IsProviderFor<PairTypeProviderComponent, __Context__, (First, Second)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@First.Second)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >>::Delegate: IsProviderFor<
                PairTypeProviderComponent,
                __Context__,
                (First, Second),
            > + PairTypeProvider<__Context__, First, Second>,
    {}
    impl<
        __Type__,
        __Context__,
        First,
        Second,
    > PairTypeProvider<__Context__, First, Second> for UseType<__Type__> {
        type Pair = __Type__;
    }
    impl<
        __Type__,
        __Context__,
        First,
        Second,
    > IsProviderFor<PairTypeProviderComponent, __Context__, (First, Second)>
    for UseType<__Type__> {}
    impl<
        __Provider__,
        __Type__,
        __Context__,
        First,
        Second,
    > PairTypeProvider<__Context__, First, Second> for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            PairTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Pair = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
        First,
        Second,
    > IsProviderFor<PairTypeProviderComponent, __Context__, (First, Second)>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            PairTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    pub trait HasLabelType<Kind> {
        type Label: Copy;
    }
    impl<__Context__, Kind> HasLabelType<Kind> for __Context__
    where
        __Context__: LabelTypeProvider<__Context__, Kind>,
    {
        type Label = <__Context__ as LabelTypeProvider<__Context__, Kind>>::Label;
    }
    ///Provider trait for [`HasLabelType`]. A provider imports this trait's component key, [`LabelTypeProviderComponent`], beside it.
    pub trait LabelTypeProvider<
        __Context__,
        Kind,
    >: IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)> {
        type Label: Copy;
    }
    impl<__Provider__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
    for __Provider__
    where
        __Provider__: DelegateComponent<LabelTypeProviderComponent>
            + IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>,
        <__Provider__ as DelegateComponent<
            LabelTypeProviderComponent,
        >>::Delegate: LabelTypeProvider<__Context__, Kind>,
    {
        type Label = <<__Provider__ as DelegateComponent<
            LabelTypeProviderComponent,
        >>::Delegate as LabelTypeProvider<__Context__, Kind>>::Label;
    }
    mod __has_label_type {
        ///Component marker for [`HasLabelType`](super::HasLabelType).
        pub struct LabelTypeProviderComponent;
        ///The short name of the key of [`HasLabelType`](super::HasLabelType), for a `type` statement.
        pub mod label_type_provider {
            ///The short name of [`LabelTypeProviderComponent`](super::LabelTypeProviderComponent), for a `type` statement.
            pub type Label = super::LabelTypeProviderComponent;
        }
    }
    pub use __has_label_type::LabelTypeProviderComponent;
    pub use __has_label_type::label_type_provider;
    impl IsTypeComponent for label_type_provider::Label {}
    impl<__Context__, Kind> LabelTypeProvider<__Context__, Kind> for UseContext
    where
        __Context__: HasLabelType<Kind>,
    {
        type Label = <__Context__ as HasLabelType<Kind>>::Label;
    }
    impl<
        __Context__,
        Kind,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)> for UseContext
    where
        __Context__: HasLabelType<Kind>,
    {}
    impl<
        __Context__,
        Kind,
        __Components__,
        __Path__,
    > LabelTypeProvider<__Context__, Kind> for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Kind)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >>::Delegate: LabelTypeProvider<__Context__, Kind>,
    {
        type Label = <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >>::Delegate as LabelTypeProvider<__Context__, Kind>>::Label;
    }
    impl<
        __Context__,
        Kind,
        __Components__,
        __Path__,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Kind)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Kind)>>::Output,
        >>::Delegate: IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
            + LabelTypeProvider<__Context__, Kind>,
    {}
    impl<__Type__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
    for UseType<__Type__>
    where
        __Type__: Copy,
    {
        type Label = __Type__;
    }
    impl<
        __Type__,
        __Context__,
        Kind,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
    for UseType<__Type__>
    where
        __Type__: Copy,
    {}
    impl<__Provider__, __Type__, __Context__, Kind> LabelTypeProvider<__Context__, Kind>
    for WithProvider<__Provider__>
    where
        __Type__: Copy,
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Label = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
        Kind,
    > IsProviderFor<LabelTypeProviderComponent, __Context__, (Kind)>
    for WithProvider<__Provider__>
    where
        __Type__: Copy,
        __Provider__: TypeProvider<
            __Context__,
            LabelTypeProviderComponent,
            Type = __Type__,
        >,
    {}
    pub trait CanJoin<First, Second> {
        fn join(&self, first: First, second: Second);
    }
    impl<__Context__, First, Second> CanJoin<First, Second> for __Context__
    where
        __Context__: Joiner<__Context__, First, Second>,
    {
        fn join(&self, first: First, second: Second) {
            <__Context__ as Joiner<
                __Context__,
                First,
                Second,
            >>::join(self, first, second)
        }
    }
    ///Provider trait for [`CanJoin`]. A provider imports this trait's component key, [`JoinerComponent`], beside it.
    pub trait Joiner<
        __Context__,
        First,
        Second,
    >: IsProviderFor<JoinerComponent, __Context__, (First, Second)> {
        fn join(__context__: &__Context__, first: First, second: Second);
    }
    impl<__Provider__, __Context__, First, Second> Joiner<__Context__, First, Second>
    for __Provider__
    where
        __Provider__: DelegateComponent<JoinerComponent>
            + IsProviderFor<JoinerComponent, __Context__, (First, Second)>,
        <__Provider__ as DelegateComponent<
            JoinerComponent,
        >>::Delegate: Joiner<__Context__, First, Second>,
    {
        fn join(__context__: &__Context__, first: First, second: Second) {
            <<__Provider__ as DelegateComponent<
                JoinerComponent,
            >>::Delegate as Joiner<
                __Context__,
                First,
                Second,
            >>::join(__context__, first, second)
        }
    }
    ///Component marker for [`CanJoin`].
    pub struct JoinerComponent;
    impl<__Context__, First, Second> Joiner<__Context__, First, Second> for UseContext
    where
        __Context__: CanJoin<First, Second>,
    {
        fn join(__context__: &__Context__, first: First, second: Second) {
            <__Context__ as CanJoin<First, Second>>::join(__context__, first, second)
        }
    }
    impl<
        __Context__,
        First,
        Second,
    > IsProviderFor<JoinerComponent, __Context__, (First, Second)> for UseContext
    where
        __Context__: CanJoin<First, Second>,
    {}
    impl<
        __Context__,
        First,
        Second,
        __Components__,
        __Path__,
    > Joiner<__Context__, First, Second> for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@First.Second)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >>::Delegate: Joiner<__Context__, First, Second>,
    {
        fn join(__context__: &__Context__, first: First, second: Second) {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
            >>::Delegate as Joiner<
                __Context__,
                First,
                Second,
            >>::join(__context__, first, second)
        }
    }
    impl<
        __Context__,
        First,
        Second,
        __Components__,
        __Path__,
    > IsProviderFor<JoinerComponent, __Context__, (First, Second)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@First.Second)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@First.Second)>>::Output,
        >>::Delegate: IsProviderFor<JoinerComponent, __Context__, (First, Second)>
            + Joiner<__Context__, First, Second>,
    {}
    impl<__Context__, First, Second> Joiner<__Context__, First, Second> for JoinAny {
        fn join(__context__: &__Context__, _first: First, _second: Second) {}
    }
    impl<
        __Context__,
        First,
        Second,
    > IsProviderFor<JoinerComponent, __Context__, (First, Second)> for JoinAny {}
    ///Provider `JoinAny` for [`Joiner`].
    pub struct JoinAny;
    pub trait CanRead<'a> {
        fn read(&self, text: &'a str) -> &'a str;
    }
    impl<'a, __Context__> CanRead<'a> for __Context__
    where
        __Context__: Reader<'a, __Context__>,
    {
        fn read(&self, text: &'a str) -> &'a str {
            <__Context__ as Reader<'a, __Context__>>::read(self, text)
        }
    }
    ///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
    pub trait Reader<
        'a,
        __Context__,
    >: IsProviderFor<ReaderComponent, __Context__, (Life<'a>)> {
        fn read(__context__: &__Context__, text: &'a str) -> &'a str;
    }
    impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ReaderComponent>
            + IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>,
        <__Provider__ as DelegateComponent<
            ReaderComponent,
        >>::Delegate: Reader<'a, __Context__>,
    {
        fn read(__context__: &__Context__, text: &'a str) -> &'a str {
            <<__Provider__ as DelegateComponent<
                ReaderComponent,
            >>::Delegate as Reader<'a, __Context__>>::read(__context__, text)
        }
    }
    ///Component marker for [`CanRead`].
    pub struct ReaderComponent;
    impl<'a, __Context__> Reader<'a, __Context__> for UseContext
    where
        __Context__: CanRead<'a>,
    {
        fn read(__context__: &__Context__, text: &'a str) -> &'a str {
            <__Context__ as CanRead<'a>>::read(__context__, text)
        }
    }
    impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
    for UseContext
    where
        __Context__: CanRead<'a>,
    {}
    impl<'a, __Context__, __Components__, __Path__> Reader<'a, __Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: Reader<'a, __Context__>,
    {
        fn read(__context__: &__Context__, text: &'a str) -> &'a str {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Reader<'a, __Context__>>::read(__context__, text)
        }
    }
    impl<
        'a,
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: Reader<'a, __Context__>,
    {}
    impl<'a, __Context__> Reader<'a, __Context__> for ReadAny {
        fn read(__context__: &__Context__, text: &'a str) -> &'a str {
            text
        }
    }
    impl<'a, __Context__> IsProviderFor<ReaderComponent, __Context__, (Life<'a>)>
    for ReadAny {}
    ///Provider `ReadAny` for [`Reader`].
    pub struct ReadAny;
}
/// An abstract type with two parameters.
pub mod paired {
    use cgp::prelude::*;
    use crate::shop::pair_type_provider::Pair;
    pub struct Paired;
    impl DelegateComponent<Pair> for Paired
    where
        TypeKey<Pair>: ::core::marker::Sized,
    {
        type Delegate = UseType<u8>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Pair, __Context__, __Params__>
    for Paired
    where
        UseType<u8>: IsProviderFor<Pair, __Context__, __Params__>,
    {}
    trait __CanUsePaired<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUsePaired<Pair, ()> for Paired {}
}
/// A component with two parameters.
pub mod wired {
    use cgp::prelude::*;
    use crate::shop::{JoinAny, JoinerComponent};
    pub struct Wired;
    impl DelegateComponent<JoinerComponent> for Wired {
        type Delegate = JoinAny;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<JoinerComponent, __Context__, __Params__> for Wired
    where
        JoinAny: IsProviderFor<JoinerComponent, __Context__, __Params__>,
    {}
    trait __CheckWired<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckWired<JoinerComponent, ()> for Wired {}
}
/// A component with a lifetime.
pub mod reading {
    use cgp::prelude::*;
    use crate::shop::{ReadAny, ReaderComponent};
    pub struct Reading;
    impl DelegateComponent<ReaderComponent> for Reading {
        type Delegate = ReadAny;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<ReaderComponent, __Context__, __Params__> for Reading
    where
        ReadAny: IsProviderFor<ReaderComponent, __Context__, __Params__>,
    {}
    trait __CanUseReading<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseReading<ReaderComponent, ()> for Reading {}
}
/// An entry for two particular types, under `open`.
pub mod opened {
    use cgp::prelude::*;
    use crate::shop::{JoinAny, JoinerComponent};
    pub struct Opened;
    impl DelegateComponent<JoinerComponent> for Opened {
        type Delegate = RedirectLookup<Opened, Path!(@JoinerComponent)>;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<JoinerComponent, __Context__, __Params__> for Opened
    where
        RedirectLookup<
            Opened,
            Path!(@JoinerComponent),
        >: IsProviderFor<JoinerComponent, __Context__, __Params__>,
    {}
    impl<
        __Wildcard__,
    > DelegateComponent<
        PathCons<JoinerComponent, PathCons<u8, PathCons<u16, __Wildcard__>>>,
    > for Opened {
        type Delegate = JoinAny;
    }
    impl<
        __Wildcard__,
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<
        PathCons<JoinerComponent, PathCons<u8, PathCons<u16, __Wildcard__>>>,
        __Context__,
        __Params__,
    > for Opened
    where
        JoinAny: IsProviderFor<
            PathCons<JoinerComponent, PathCons<u8, PathCons<u16, __Wildcard__>>>,
            __Context__,
            __Params__,
        >,
    {}
    trait __CheckOpened<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckOpened<JoinerComponent, ()> for Opened {}
}
/// No entry, so the wiring is what is missing.
pub mod unwired {
    use cgp::prelude::*;
    use crate::shop::JoinerComponent;
    pub struct Unwired;
    trait __CheckUnwired<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CheckUnwired<JoinerComponent, ()> for Unwired {}
}
/// One parameter, and a bound that the type misses.
pub mod labeled {
    use cgp::prelude::*;
    use crate::shop::label_type_provider::Label;
    pub struct Labeled;
    impl DelegateComponent<Label> for Labeled
    where
        TypeKey<Label>: ::core::marker::Sized,
    {
        type Delegate = UseType<String>;
    }
    impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
    for Labeled
    where
        UseType<String>: IsProviderFor<Label, __Context__, __Params__>,
    {}
    trait __CanUseLabeled<
        __Component__,
        __Params__: ?Sized,
    >: CanUseComponent<__Component__, __Params__> {}
    impl __CanUseLabeled<Label, ()> for Labeled {}
}
fn main() {}
