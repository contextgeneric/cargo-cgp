#![feature(prelude_import)]
//! Provider headers in several forms, for components whose keys take lifetimes alone.
//!
//! Two headers name the trait by a path, one of them under `#[cgp_new_provider]`. A key takes two
//! lifetimes, and one macro of the program writes two headers. Each header gives one `[CGP-E070]`,
//! whose `help` gives the key the lifetimes that the header writes.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub mod parts {
    use cgp::prelude::*;
    pub trait CanRead<'a> {
        fn read(&self, source: &'a str) -> &'a str;
    }
    impl<'a, __Context__> CanRead<'a> for __Context__
    where
        __Context__: Reader<'a, __Context__>,
    {
        fn read(&self, source: &'a str) -> &'a str {
            <__Context__ as Reader<'a, __Context__>>::read(self, source)
        }
    }
    ///Provider trait for [`CanRead`]. A provider imports this trait's component key, [`ReaderComponent`], beside it.
    pub trait Reader<
        'a,
        __Context__,
    >: IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)> {
        fn read(__context__: &__Context__, source: &'a str) -> &'a str;
    }
    impl<'a, __Provider__, __Context__> Reader<'a, __Context__> for __Provider__
    where
        __Provider__: DelegateComponent<ReaderComponent<'a>>
            + IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>,
        <__Provider__ as DelegateComponent<
            ReaderComponent<'a>,
        >>::Delegate: Reader<'a, __Context__>,
    {
        fn read(__context__: &__Context__, source: &'a str) -> &'a str {
            <<__Provider__ as DelegateComponent<
                ReaderComponent<'a>,
            >>::Delegate as Reader<'a, __Context__>>::read(__context__, source)
        }
    }
    ///Component marker for [`CanRead`].
    pub struct ReaderComponent<'a>(pub ::core::marker::PhantomData<Life<'a>>);
    impl<'a, __Context__> Reader<'a, __Context__> for UseContext
    where
        __Context__: CanRead<'a>,
    {
        fn read(__context__: &__Context__, source: &'a str) -> &'a str {
            <__Context__ as CanRead<'a>>::read(__context__, source)
        }
    }
    impl<'a, __Context__> IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>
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
        fn read(__context__: &__Context__, source: &'a str) -> &'a str {
            <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as Reader<'a, __Context__>>::read(__context__, source)
        }
    }
    impl<
        'a,
        __Context__,
        __Components__,
        __Path__,
    > IsProviderFor<ReaderComponent<'a>, __Context__, (Life<'a>)>
    for RedirectLookup<__Components__, __Path__>
    where
        __Components__: DelegateComponent<__Path__>,
        <__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate: Reader<'a, __Context__>,
    {}
}
pub trait CanPick<'a, 'b> {
    fn pick(&self, first: &'a str, second: &'b str) -> &'a str;
}
impl<'a, 'b, __Context__> CanPick<'a, 'b> for __Context__
where
    __Context__: Picker<'a, 'b, __Context__>,
{
    fn pick(&self, first: &'a str, second: &'b str) -> &'a str {
        <__Context__ as Picker<'a, 'b, __Context__>>::pick(self, first, second)
    }
}
///Provider trait for [`CanPick`]. A provider imports this trait's component key, [`PickerComponent`], beside it.
pub trait Picker<
    'a,
    'b,
    __Context__,
>: IsProviderFor<PickerComponent<'a, 'b>, __Context__, (Life<'a>, Life<'b>)> {
    fn pick(__context__: &__Context__, first: &'a str, second: &'b str) -> &'a str;
}
impl<'a, 'b, __Provider__, __Context__> Picker<'a, 'b, __Context__> for __Provider__
where
    __Provider__: DelegateComponent<PickerComponent<'a, 'b>>
        + IsProviderFor<PickerComponent<'a, 'b>, __Context__, (Life<'a>, Life<'b>)>,
    <__Provider__ as DelegateComponent<
        PickerComponent<'a, 'b>,
    >>::Delegate: Picker<'a, 'b, __Context__>,
{
    fn pick(__context__: &__Context__, first: &'a str, second: &'b str) -> &'a str {
        <<__Provider__ as DelegateComponent<
            PickerComponent<'a, 'b>,
        >>::Delegate as Picker<'a, 'b, __Context__>>::pick(__context__, first, second)
    }
}
///Component marker for [`CanPick`].
pub struct PickerComponent<'a, 'b>(
    pub ::core::marker::PhantomData<(Life<'a>, Life<'b>)>,
);
impl<'a, 'b, __Context__> Picker<'a, 'b, __Context__> for UseContext
where
    __Context__: CanPick<'a, 'b>,
{
    fn pick(__context__: &__Context__, first: &'a str, second: &'b str) -> &'a str {
        <__Context__ as CanPick<'a, 'b>>::pick(__context__, first, second)
    }
}
impl<
    'a,
    'b,
    __Context__,
> IsProviderFor<PickerComponent<'a, 'b>, __Context__, (Life<'a>, Life<'b>)>
for UseContext
where
    __Context__: CanPick<'a, 'b>,
{}
impl<'a, 'b, __Context__, __Components__, __Path__> Picker<'a, 'b, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: Picker<'a, 'b, __Context__>,
{
    fn pick(__context__: &__Context__, first: &'a str, second: &'b str) -> &'a str {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Picker<'a, 'b, __Context__>>::pick(__context__, first, second)
    }
}
impl<
    'a,
    'b,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<PickerComponent<'a, 'b>, __Context__, (Life<'a>, Life<'b>)>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: Picker<'a, 'b, __Context__>,
{}
impl<'a, __Context__> parts::Reader<'a, __Context__> for ReadThroughModule {
    fn read(__context__: &__Context__, source: &'a str) -> &'a str {
        source
    }
}
impl<'a, __Context__> IsProviderFor<parts::ReaderComponent, __Context__, (Life<'a>)>
for ReadThroughModule {}
///Provider `ReadThroughModule` for [`Reader`](parts::Reader).
pub struct ReadThroughModule;
impl<'a, Context> crate::parts::Reader<'a, Context> for ReadByContext {
    fn read(_context: &Context, source: &'a str) -> &'a str {
        source
    }
}
impl<'a, Context> IsProviderFor<crate::parts::ReaderComponent, Context, (Life<'a>)>
for ReadByContext {}
///Provider `ReadByContext` for [`Reader`](crate::parts::Reader).
pub struct ReadByContext;
impl<'x, __Context__> Picker<'x, 'static, __Context__> for PickFirst {
    fn pick(
        __context__: &__Context__,
        first: &'x str,
        _second: &'static str,
    ) -> &'x str {
        first
    }
}
impl<
    'x,
    __Context__,
> IsProviderFor<PickerComponent, __Context__, (Life<'x>, Life<'static>)> for PickFirst {}
///Provider `PickFirst` for [`Picker`].
pub struct PickFirst;
macro_rules! pick_by {
    ($provider:ident) => {
        #[cgp_impl(new $provider)] impl <'a, 'b > Picker <'a, 'b > { fn pick(& self,
        first : &'a str, _second : &'b str) -> &'a str { first } }
    };
}
impl<'a, 'b, __Context__> Picker<'a, 'b, __Context__> for PickOnce {
    fn pick(__context__: &__Context__, first: &'a str, _second: &'b str) -> &'a str {
        first
    }
}
impl<
    'a,
    'b,
    __Context__,
> IsProviderFor<PickerComponent, __Context__, (Life<'a>, Life<'b>)> for PickOnce {}
///Provider `PickOnce` for [`Picker`].
pub struct PickOnce;
impl<'a, 'b, __Context__> Picker<'a, 'b, __Context__> for PickAgain {
    fn pick(__context__: &__Context__, first: &'a str, _second: &'b str) -> &'a str {
        first
    }
}
impl<
    'a,
    'b,
    __Context__,
> IsProviderFor<PickerComponent, __Context__, (Life<'a>, Life<'b>)> for PickAgain {}
///Provider `PickAgain` for [`Picker`].
pub struct PickAgain;
fn main() {}
