//! The name map that the rewrite's tests share, and the rewrites over a given map.

use std::collections::HashMap;

use cargo_cgp_rewrite::{
    ComponentNameMap, ComponentTraitNames, RewriteMessage as _, RewriteRequiredFor as _,
    RewriteTraitBound as _,
};
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

/// A context that holds a name map alone. It borrows the map, so a test can use one map for several
/// calls.
struct NamesCx<'a> {
    /// The traits behind each component marker.
    names: &'a ComponentNameMap,
}

// The derive would give the borrow itself as the field's type, where the rewrite asks for the map.
impl HasField<Symbol!("names")> for NamesCx<'_> {
    type Value = ComponentNameMap;

    fn get_field(&self, _tag: PhantomData<Symbol!("names")>) -> &ComponentNameMap {
        self.names
    }
}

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

/// A lazily-initialized map over [`names`], in place of the one built from the compiler.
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
