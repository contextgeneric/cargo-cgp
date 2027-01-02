//! A `#[cgp_module]` whose `#[use_type]` names `HasCurrencyType` while the module's body does not
//! import it. The module's attributes resolve inside the module, where the generated traits and
//! impls live, so the generated bound names a trait the module cannot see (`E0405`). The fix is a
//! `use` of the trait in the module's body, as `use super::HasCurrencyType;`.
//!
//! CGP error class: out-of-scope generated name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/out-of-scope-generated-name.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod amounts {
    pub struct Amount {
        pub currency: Currency,
    }
}

fn main() {}
