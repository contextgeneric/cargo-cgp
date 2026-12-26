//! A variant extracted from an enum that has none.
//!
//! `Never` declares no variant, and the call extracts `Circle` from it. Both blocks name the
//! generated type of the extractor and its unmet `ExtractField` bound, where an enum with another
//! variant reads ``missing variant `Circle` on `Shape` ``.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E050 CGP-E104 CGP-E117

use cgp::core::field::traits::{ExtractField, HasExtractor, HasExtractorRef};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Never {}

pub fn into_circle(shape: Never) {
    let _ = shape
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>);
}

pub fn as_circle(shape: &Never) {
    let _ = shape
        .extractor_ref()
        .extract_field(PhantomData::<Symbol!("Circle")>);
}

fn main() {}
