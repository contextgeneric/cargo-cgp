#![feature(prelude_import)]
//! Undeclared items whose modules have the trait under another name than its declaration's.
//!
//! The name comes from a `use … as`, through a glob of the parent module, through a glob of a
//! module that re-exports the trait, or through a glob of another crate's module. Each help writes
//! the name that the module has, with the arguments that the call fixes, so each attribute compiles
//! as it stands.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
pub mod traits {
    use cgp::prelude::*;
    pub trait CanFormat<Value> {
        fn format(&self, value: Value) -> String;
    }
    impl<__Context__, Value> CanFormat<Value> for __Context__
    where
        __Context__: Formatter<__Context__, Value>,
    {
        fn format(&self, value: Value) -> String {
            <__Context__ as Formatter<__Context__, Value>>::format(self, value)
        }
    }
    ///Provider trait for [`CanFormat`]. A provider imports this trait's component key, [`FormatterComponent`], beside it.
    pub trait Formatter<
        __Context__,
        Value,
    >: IsProviderFor<FormatterComponent, __Context__, (Value)> {
        fn format(__context__: &__Context__, value: Value) -> String;
    }
    impl<__Provider__, __Context__, Value> Formatter<__Context__, Value> for __Provider__
    where
        __Provider__: DelegateComponent<FormatterComponent>
            + IsProviderFor<FormatterComponent, __Context__, (Value)>,
        <__Provider__ as DelegateComponent<
            FormatterComponent,
        >>::Delegate: Formatter<__Context__, Value>,
    {
        fn format(__context__: &__Context__, value: Value) -> String {
            <<__Provider__ as DelegateComponent<
                FormatterComponent,
            >>::Delegate as Formatter<__Context__, Value>>::format(__context__, value)
        }
    }
    ///Component marker for [`CanFormat`].
    pub struct FormatterComponent;
    impl<__Context__, Value> Formatter<__Context__, Value> for UseContext
    where
        __Context__: CanFormat<Value>,
    {
        fn format(__context__: &__Context__, value: Value) -> String {
            <__Context__ as CanFormat<Value>>::format(__context__, value)
        }
    }
    impl<__Context__, Value> IsProviderFor<FormatterComponent, __Context__, (Value)>
    for UseContext
    where
        __Context__: CanFormat<Value>,
    {}
    impl<__Context__, Value, __Components__, __Path__> Formatter<__Context__, Value>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Value)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate: Formatter<__Context__, Value>,
    {
        fn format(__context__: &__Context__, value: Value) -> String {
            <<__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<Path!(@Value)>>::Output,
            >>::Delegate as Formatter<__Context__, Value>>::format(__context__, value)
        }
    }
    impl<
        __Context__,
        Value,
        __Components__,
        __Path__,
    > IsProviderFor<FormatterComponent, __Context__, (Value)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Path__: ConcatPath<Path!(@Value)>,
        __Components__: DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >,
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Value)>>::Output,
        >>::Delegate: IsProviderFor<FormatterComponent, __Context__, (Value)>
            + Formatter<__Context__, Value>,
    {}
    pub trait HasNameType {
        type Name;
    }
    impl<__Context__> HasNameType for __Context__
    where
        __Context__: NameTypeProvider<__Context__>,
    {
        type Name = <__Context__ as NameTypeProvider<__Context__>>::Name;
    }
    ///Provider trait for [`HasNameType`]. A provider imports this trait's component key, [`NameTypeProviderComponent`], beside it.
    pub trait NameTypeProvider<
        __Context__,
    >: IsProviderFor<NameTypeProviderComponent, __Context__, ()> {
        type Name;
    }
    impl<__Provider__, __Context__> NameTypeProvider<__Context__> for __Provider__
    where
        __Provider__: DelegateComponent<NameTypeProviderComponent>
            + IsProviderFor<NameTypeProviderComponent, __Context__, ()>,
        <__Provider__ as DelegateComponent<
            NameTypeProviderComponent,
        >>::Delegate: NameTypeProvider<__Context__>,
    {
        type Name = <<__Provider__ as DelegateComponent<
            NameTypeProviderComponent,
        >>::Delegate as NameTypeProvider<__Context__>>::Name;
    }
    mod __has_name_type {
        ///Component marker for [`HasNameType`](super::HasNameType).
        pub struct NameTypeProviderComponent;
        ///The short name of the key of [`HasNameType`](super::HasNameType), for a `type` statement.
        pub mod name_type_provider {
            ///The short name of [`NameTypeProviderComponent`](super::NameTypeProviderComponent), for a `type` statement.
            pub type Name = super::NameTypeProviderComponent;
        }
    }
    pub use __has_name_type::NameTypeProviderComponent;
    pub use __has_name_type::name_type_provider;
    impl IsTypeComponent for name_type_provider::Name {}
    impl<__Context__> NameTypeProvider<__Context__> for UseContext
    where
        __Context__: HasNameType,
    {
        type Name = <__Context__ as HasNameType>::Name;
    }
    impl<__Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
    for UseContext
    where
        __Context__: HasNameType,
    {}
    impl<__Context__, __Components__, __Path__> NameTypeProvider<__Context__>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: NameTypeProvider<__Context__>,
    {
        type Name = <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as NameTypeProvider<__Context__>>::Name;
    }
    impl<
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<NameTypeProviderComponent, __Context__, ()>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: IsProviderFor<NameTypeProviderComponent, __Context__, ()>
            + NameTypeProvider<__Context__>,
    {}
    impl<__Type__, __Context__> NameTypeProvider<__Context__> for UseType<__Type__> {
        type Name = __Type__;
    }
    impl<__Type__, __Context__> IsProviderFor<NameTypeProviderComponent, __Context__, ()>
    for UseType<__Type__> {}
    impl<__Provider__, __Type__, __Context__> NameTypeProvider<__Context__>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            NameTypeProviderComponent,
            Type = __Type__,
        >,
    {
        type Name = __Type__;
    }
    impl<
        __Provider__,
        __Type__,
        __Context__,
    > IsProviderFor<NameTypeProviderComponent, __Context__, ()>
    for WithProvider<__Provider__>
    where
        __Provider__: TypeProvider<
            __Context__,
            NameTypeProviderComponent,
            Type = __Type__,
        >,
    {}
}
pub mod exports {
    pub use super::traits::CanFormat as Renders;
}
pub mod renamed {
    use cgp::prelude::*;
    use super::traits::CanFormat as Formats;
    ///The trait for the `format_count` operation.
    pub trait FormatCount {
        ///The `format_count` operation.
        fn format_count(&self) -> String;
    }
    impl<__Context__> FormatCount for __Context__ {
        fn format_count(&self) -> String {
            self.format(1_u8)
        }
    }
    pub mod inside {
        use super::*;
        ///The trait for the `format_flag` operation.
        pub trait FormatFlag {
            ///The `format_flag` operation.
            fn format_flag(&self) -> String;
        }
        impl<__Context__> FormatFlag for __Context__ {
            fn format_flag(&self) -> String {
                Self::format(self, true)
            }
        }
    }
}
pub mod by_glob {
    use cgp::prelude::*;
    use super::exports::*;
    ///The trait for the `format_letter` operation.
    pub trait FormatLetter {
        ///The `format_letter` operation.
        fn format_letter(&self) -> String;
    }
    impl<__Context__> FormatLetter for __Context__ {
        fn format_letter(&self) -> String {
            self.format('a')
        }
    }
}
pub mod with_a_hidden_name {
    use cgp::prelude::*;
    use super::exports::*;
    use super::traits::CanFormat as Formats;
    pub trait Renders {}
    ///The trait for the `format_digit` operation.
    pub trait FormatDigit {
        ///The `format_digit` operation.
        fn format_digit(&self) -> String;
    }
    impl<__Context__> FormatDigit for __Context__ {
        fn format_digit(&self) -> String {
            self.format(1_u64)
        }
    }
}
pub mod in_a_module {
    use cgp::prelude::*;
    mod letters {
        use super::super::traits::CanFormat as Formats;
        ///The trait for the `letters` module.
        pub trait Letters {
            ///The `format_text` operation.
            fn format_text(&self, text: String) -> String;
        }
        impl<__Context__> Letters for __Context__ {
            fn format_text(&self, text: String) -> String {
                self.format(text)
            }
        }
    }
    pub use letters::*;
}
pub mod by_foreign_glob {
    use cgp::prelude::*;
    use cgp_test_component_library::counts::*;
    ///The trait for the `doubled` operation.
    pub trait Doubled {
        ///The `doubled` operation.
        fn doubled(&self) -> u64;
    }
    impl<__Context__> Doubled for __Context__ {
        fn doubled(&self) -> u64 {
            self.count_all() * 2
        }
    }
}
pub mod provider {
    use cgp::prelude::*;
    use super::traits::{
        Formatter as FormatProvider, FormatterComponent as FormatProviderComponent,
    };
    impl<__Context__, Inner> FormatProvider<__Context__, u16> for FormatTwice<Inner> {
        fn format(__context__: &__Context__, _value: u16) -> String {
            Inner::format(__context__, 2_u8)
        }
    }
    impl<__Context__, Inner> IsProviderFor<FormatProviderComponent, __Context__, (u16)>
    for FormatTwice<Inner> {}
    ///Provider `FormatTwice` for [`FormatProvider`].
    pub struct FormatTwice<Inner>(pub ::core::marker::PhantomData<Inner>);
}
pub mod abstract_type {
    use cgp::prelude::*;
    use super::traits::HasNameType as NameType;
    ///The trait for the `has_name` operation.
    pub trait HasName {
        ///The `has_name` operation.
        fn has_name(&self) -> bool;
    }
    impl<__Context__> HasName for __Context__ {
        fn has_name(&self) -> bool {
            let name: Option<Self::Name> = None;
            name.is_some()
        }
    }
}
fn main() {}
