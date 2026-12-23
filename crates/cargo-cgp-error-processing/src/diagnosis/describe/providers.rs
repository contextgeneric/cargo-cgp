//! Wording the causes in what a component is wired to.

use cgp::prelude::*;

use crate::code::{
    DEP_NOT_A_PROVIDER, DEP_PROVIDER_FOR_OTHER_ARGUMENTS, DEP_WIRING_WITHOUT_PROVIDER_FOR,
};
use crate::diagnosis::cause::{CauseDescriber, CauseDescriberComponent};
use crate::diagnosis::leaf::{NotAProvider, ProviderForOtherArguments, WiringWithoutProviderFor};

/// Words a type wired where a provider was expected.
#[cgp_impl(new DescribeNotAProvider)]
impl CauseDescriber<NotAProvider> {
    fn describe_cause(&self, cause: &NotAProvider) -> String {
        format!(
            "`{}` is not a provider of `{}`",
            cause.provider, cause.provider_trait
        )
    }

    fn cause_code(&self, _cause: &NotAProvider) -> &'static str {
        DEP_NOT_A_PROVIDER
    }
}

/// Words a provider for other arguments by the arguments its impls take and the one the wiring
/// gives.
#[cgp_impl(new DescribeProviderForOtherArguments)]
impl CauseDescriber<ProviderForOtherArguments> {
    fn describe_cause(&self, cause: &ProviderForOtherArguments) -> String {
        let ProviderForOtherArguments {
            provider,
            provider_trait,
            param,
            provided,
            required,
        } = cause;
        // The context reads as the `for` of the `#[cgp_impl]` header that names it; a component
        // argument reads as the parameter it binds.
        let argument = |ty: &str| match param {
            Some(param) => format!("`{param} = {ty}`"),
            None => format!("`{ty}`"),
        };
        let provided: Vec<String> = provided.iter().map(|ty| argument(ty)).collect();
        let preposition = if param.is_some() { "with" } else { "for" };
        format!(
            "`{provider}` implements `{provider_trait}` only {preposition} {}, not {}",
            provided.join(" or "),
            argument(required)
        )
    }

    fn cause_code(&self, _cause: &ProviderForOtherArguments) -> &'static str {
        DEP_PROVIDER_FOR_OTHER_ARGUMENTS
    }
}

/// Words a hand-written entry without an `IsProviderFor` impl.
#[cgp_impl(new DescribeWiringWithoutProviderFor)]
impl CauseDescriber<WiringWithoutProviderFor> {
    fn describe_cause(&self, cause: &WiringWithoutProviderFor) -> String {
        format!(
            "the wiring of `{}` on `{}` has no `IsProviderFor` impl",
            cause.component, cause.owner
        )
    }

    fn cause_code(&self, _cause: &WiringWithoutProviderFor) -> &'static str {
        DEP_WIRING_WITHOUT_PROVIDER_FOR
    }
}
