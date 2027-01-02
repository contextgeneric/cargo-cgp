//! A variant extracted from an enum that has none.
//!
//! `Never` declares no variant, and two calls extract `Circle` from it, by value and by reference.
//! One block leads with ``[CGP-E050] missing variant `Circle` on `Never` `` for both, and its tree
//! names the extractor in words.
//!
//! CGP error class: extensible data (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/data/extensible-data.md).

//@quality: acceptable
//@codes: CGP-E050 CGP-E104 CGP-E120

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
