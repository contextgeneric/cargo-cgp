//! A provider check of a generic context, for a component that shares its name with another one.
//!
//! The walk leaves a check with a type parameter to the text rewrite, so rustc's headline stays.
//! The note that names the provider trait behind the key leaves its module out.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub mod metric {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    pub trait CanMeasure {
        fn measure(&self) -> f64;
    }
}

pub mod imperial {
    use cgp::prelude::*;

    #[cgp_component(Measurer)]
    pub trait CanMeasure {
        fn measure(&self) -> u32;
    }
}

#[cgp_impl(new MeasureHeight)]
impl metric::Measurer {
    fn measure(&self, #[implicit] height: f64) -> f64 {
        height
    }
}

#[derive(HasField)]
pub struct App<T> {
    pub value: T,
}

delegate_components! {
    <T> App<T> {
        metric::MeasurerComponent: MeasureHeight,
    }
}

check_components! {
    #[check_providers(MeasureHeight)]
    <T> App<T> {
        metric::MeasurerComponent,
    }
}

fn main() {}
