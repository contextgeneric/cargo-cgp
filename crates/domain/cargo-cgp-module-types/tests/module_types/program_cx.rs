//! A program given as lists, which answers what the decisions ask.

use cargo_cgp_module_types::{ModuleType, ModuleTypeLister, ModuleTypeListerComponent};
use cgp::prelude::*;

/// A program.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    /// The types of its modules.
    pub module_types: Vec<ModuleType>,
}

#[cgp_impl(new ListGivenTypes)]
impl ModuleTypeLister {
    fn module_types(&self, #[implicit] module_types: &Vec<ModuleType>) -> Vec<ModuleType> {
        module_types.clone()
    }
}

delegate_components! {
    ProgramCx {
        ModuleTypeListerComponent: ListGivenTypes,
    }
}

/// The type `name` of the module at the path `module`, whose trait is `trait_name`.
pub fn module_type(name: &str, module: &str, trait_name: &str) -> ModuleType {
    ModuleType {
        name: name.to_owned(),
        module_name: module.rsplit("::").next().unwrap_or(module).to_owned(),
        trait_path: format!("{module}::{trait_name}"),
        hidden_path: format!("{module}::__{name}"),
    }
}

/// A program with the types `module_types` alone.
pub fn with_types(module_types: Vec<ModuleType>) -> ProgramCx {
    ProgramCx { module_types }
}

/// The types of a program with a module of shapes and one with generic parameters.
pub fn shapes_and_tags() -> Vec<ModuleType> {
    vec![
        module_type("Label", "shapes", "HasShapeTypes"),
        module_type("Color", "shapes", "HasShapeTypes"),
        module_type("Tagged", "tags", "Tags"),
    ]
}
