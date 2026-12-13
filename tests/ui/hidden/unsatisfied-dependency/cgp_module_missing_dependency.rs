//! A `#[cgp_module]` function reads an implicit `max` field that the context lacks, and `main`
//! calls it. The module's blanket impl requires `HasField` for every implicit argument, so the call
//! fails with the `E0599` "method exists but its trait bounds were not satisfied" form. The fix is
//! to give the context the field the module reads.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod limits {
    use super::HasCurrencyType;

    pub fn limit(&self, #[implicit] max: u32) -> u32 {
        max
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

fn main() {
    let _ = App.limit();
}
