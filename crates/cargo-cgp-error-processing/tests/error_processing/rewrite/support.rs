//! The name map the rewrite's tests and the overflow tests share, and the rewrites over a given
//! map.

use std::collections::HashMap;

use cargo_cgp_error_processing::rewrite::{
    ComponentNameMap, ComponentTraitNames, RewriteMessage as _, RewriteRequiredFor as _,
    RewriteTraitBound as _,
};
use cargo_cgp_error_processing::{RewriteWiringOverflow as _, WiringOverflow};

use crate::error_processing::support::NamesCx;

/// The fixed map every test's [`ComponentNameMap`] initializes to.
pub fn names() -> HashMap<String, ComponentTraitNames> {
    let mut map = HashMap::new();
    map.insert(
        "AreaCalculatorComponent".to_owned(),
        ComponentTraitNames {
            consumer: "CanCalculateArea".to_owned(),
            provider: "AreaCalculator".to_owned(),
            params: 0,
        },
    );
    map
}

/// A lazily-initialized map over [`names`], the driver-side `ComponentNameMap` stand-in.
pub fn name_map() -> ComponentNameMap {
    ComponentNameMap::new(names)
}

/// The rewrite of `message`, whichever wiring form it takes.
pub fn rewrite_message(message: &str, names: &ComponentNameMap) -> Option<String> {
    NamesCx { names }.rewrite_message(message)
}

/// The rewrite of the obligation-chain note `message`.
pub fn rewrite_required_for(message: &str, names: &ComponentNameMap) -> Option<String> {
    NamesCx { names }.rewrite_required_for(message)
}

/// The rewrite of the trait-bound header `message`.
pub fn rewrite_trait_bound(message: &str, names: &ComponentNameMap) -> Option<String> {
    NamesCx { names }.rewrite_trait_bound(message)
}

/// The rewrite of the overflow header `message`, for a lookup that never resolves by `overflow`.
pub fn rewrite_wiring_overflow(
    message: &str,
    names: &ComponentNameMap,
    overflow: &WiringOverflow,
) -> Option<String> {
    NamesCx { names }.rewrite_wiring_overflow(message, overflow)
}
