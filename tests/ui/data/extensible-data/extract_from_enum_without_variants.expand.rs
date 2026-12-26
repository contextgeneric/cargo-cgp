#![feature(prelude_import)]
//! A variant extracted from an enum that has none.
//!
//! `Never` declares no variant, and the call extracts `Circle` from it. Both blocks name the
//! generated type of the extractor and its unmet `ExtractField` bound, where an enum with another
//! variant reads ``missing variant `Circle` on `Shape` ``.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::core::field::traits::{ExtractField, HasExtractor, HasExtractorRef};
use cgp::prelude::*;
pub enum Never {}
impl HasFields for Never {
    type Fields = Void;
}
impl HasFieldsRef for Never {
    type FieldsRef<'__a> = Void where Self: '__a;
}
impl FromFields for Never {
    fn from_fields(rest: <Self as HasFields>::Fields) -> Self {
        match rest {}
    }
}
impl ToFields for Never {
    fn to_fields(self) -> <Self as HasFields>::Fields {
        match self {}
    }
}
impl ToFieldsRef for Never {
    fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
    where
        Self: '__a,
    {
        match *self {}
    }
}
///The partial extractor for [`Never`].
pub enum __PartialNever {}
///The borrowed partial extractor for [`Never`].
pub enum __PartialRefNever {}
impl PartialData for __PartialNever {
    type Target = Never;
}
impl PartialData for __PartialRefNever {
    type Target = Never;
}
impl HasExtractor for Never {
    type Extractor = __PartialNever;
    fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
        match self {}
    }
    fn from_extractor(extractor: <Self as HasExtractor>::Extractor) -> Self {
        match extractor {}
    }
}
impl HasExtractorRef for Never {
    type ExtractorRef<'__a__> = __PartialRefNever where Self: '__a__;
    fn extractor_ref<'__a__>(
        &'__a__ self,
    ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
        match *self {}
    }
}
impl HasExtractorMut for Never {
    type ExtractorMut<'__a__> = __PartialRefNever where Self: '__a__;
    fn extractor_mut<'__a__>(
        &'__a__ mut self,
    ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
        match *self {}
    }
}
impl FinalizeExtract for __PartialNever {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl FinalizeExtract for __PartialRefNever {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
impl<__Component__> DelegateComponent<__Component__> for __PartialNever {
    type Delegate = Never;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialNever
where
    Never: IsProviderFor<__Component__, __Context__, __Params__>,
{}
impl<__Component__> DelegateComponent<__Component__> for __PartialRefNever {
    type Delegate = Never;
}
impl<
    __Component__,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<__Component__, __Context__, __Params__> for __PartialRefNever
where
    Never: IsProviderFor<__Component__, __Context__, __Params__>,
{}
pub fn into_circle(shape: Never) {
    let _ = shape.to_extractor().extract_field(PhantomData::<Symbol!("Circle")>);
}
pub fn as_circle(shape: &Never) {
    let _ = shape.extractor_ref().extract_field(PhantomData::<Symbol!("Circle")>);
}
fn main() {}
