//! A program given as lists, which answers what the decisions ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasDefIdType, HasSpanType, MacroImplRecognizer,
    MacroImplRecognizerComponent, SpanTypeProviderComponent,
};
use cargo_cgp_module_types::{
    AliasUse, AliasUseFinder, AliasUseFinderComponent, DefinitionContextReader,
    DefinitionContextReaderComponent, HasAliasUseType, ModuleAlias, ModuleAliasReader,
    ModuleAliasReaderComponent, ModuleType, ModuleTypeLister, ModuleTypeListerComponent,
};
use cgp::prelude::*;

/// The impl that a macro of CGP wrote.
pub const DEFINITION: &str = "the impl of a definition";

/// A program. A place and a definition are named by a text.
#[derive(Clone, HasField)]
pub struct ProgramCx {
    /// The context of the definition that every place is in.
    pub definition_context: Option<String>,
    /// The types of its modules.
    pub module_types: Vec<ModuleType>,
    /// The aliases of its modules' types.
    pub aliases: Vec<(&'static str, ModuleAlias)>,
    /// The paths that name an alias, each with its place.
    pub uses: Vec<(&'static str, AliasUse<ProgramCx>)>,
}

#[cgp_impl(new ListGivenTypes)]
impl ModuleTypeLister {
    fn module_types(&self, #[implicit] module_types: &Vec<ModuleType>) -> Vec<ModuleType> {
        module_types.clone()
    }
}

#[cgp_impl(new GiveOneContext)]
#[use_type(HasSpanType.{Span = &'static str})]
impl DefinitionContextReader {
    fn definition_context_at(
        &self,
        #[implicit] definition_context: &Option<String>,
        _caret: Span,
    ) -> Option<String> {
        definition_context.clone()
    }
}

#[cgp_impl(new FindGivenAlias)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl ModuleAliasReader {
    fn module_alias(
        &self,
        #[implicit] aliases: &Vec<(&'static str, ModuleAlias)>,
        item: DefId,
    ) -> Option<ModuleAlias> {
        let mut aliases = aliases.iter();
        Some(aliases.find(|(alias, _)| *alias == item)?.1.clone())
    }
}

#[cgp_impl(new FindGivenUse)]
#[use_type(HasSpanType.{Span = &'static str}, HasAliasUseType.{open AliasUse})]
impl AliasUseFinder for ProgramCx {
    fn alias_use_at(&self, caret: Span) -> Option<AliasUse> {
        let mut uses = self.uses.iter();
        Some(uses.find(|(place, _)| *place == caret)?.1.clone())
    }
}

#[cgp_impl(new RecognizeGivenImpl)]
#[use_type(HasDefIdType.{DefId = &'static str})]
impl MacroImplRecognizer {
    fn is_definition_impl(&self, impl_did: DefId) -> bool {
        impl_did == DEFINITION
    }
}

delegate_components! {
    ProgramCx {
        SpanTypeProviderComponent: UseType<&'static str>,
        DefIdTypeProviderComponent: UseType<&'static str>,
        ModuleTypeListerComponent: ListGivenTypes,
        DefinitionContextReaderComponent: GiveOneContext,
        ModuleAliasReaderComponent: FindGivenAlias,
        AliasUseFinderComponent: FindGivenUse,
        MacroImplRecognizerComponent: RecognizeGivenImpl,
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

/// A program with the types `module_types`, whose places are in a definition on `__Context__`.
pub fn with_types(module_types: Vec<ModuleType>) -> ProgramCx {
    ProgramCx {
        definition_context: Some("__Context__".to_owned()),
        module_types,
        aliases: Vec::new(),
        uses: Vec::new(),
    }
}

/// The types of a program with a module of shapes and one with generic parameters.
pub fn shapes_and_tags() -> Vec<ModuleType> {
    vec![
        module_type("Label", "shapes", "HasShapeTypes"),
        module_type("Color", "shapes", "HasShapeTypes"),
        module_type("Tagged", "tags", "Tags"),
    ]
}
