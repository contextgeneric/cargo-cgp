//! The rustc-free model and wording for a wiring key or value that does not resolve, including a
//! provider header's derived component key.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::{
    CGP_IMPL_PROVIDER_NOT_DECLARED, COMPONENT_NOT_IMPORTED, CONSUMER_TRAIT_AS_KEY,
    DERIVED_COMPONENT_NAME, KEY_NAMES_NO_COMPONENT, PATH_TYPE_NOT_DECLARED, PROVIDER_NOT_DECLARED,
};

/// A wiring key, a wiring value, a `#[cgp_impl]` provider, or the component a provider header
/// derives, that does not resolve.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum UnresolvedWiringName {
    /// `[CGP-E040]`: a key names a consumer trait.
    ConsumerTraitAsKey(ConsumerTraitAsKey),
    /// `[CGP-E041]`: a component exists but is not in scope.
    ComponentNotImported(ComponentNotImported),
    /// `[CGP-E041]`: the module a provider header names its trait through lacks the component.
    ComponentNotInModule(ComponentNotInModule),
    /// `[CGP-E041]`: the crate that defines a component does not export it.
    ComponentPrivate(ComponentPrivate),
    /// `[CGP-E070]`: a provider header derives a name that is not its component's.
    DerivedComponentName(DerivedComponentName),
    /// `[CGP-E042]`: a key guessed from a consumer trait's name names no component.
    KeyNamesNoComponent(KeyNamesNoComponent),
    /// `[CGP-E042]`: a key is close to the name of a component.
    MisspelledKey(MisspelledKey),
    /// `[CGP-E041]`: a `type` statement names an abstract type that is not in scope.
    TypeNotImported(TypeNotImported),
    /// `[CGP-E042]`: the name in a `type` statement is close to that of an abstract type.
    MisspelledTypeName(MisspelledTypeName),
    /// `[CGP-E043]`: a value names a provider that is never declared.
    ProviderNotDeclared(ProviderNotDeclared),
    /// `[CGP-E038]`: `#[cgp_impl]` names a provider struct that is never declared.
    CgpImplProviderNotDeclared(CgpImplProviderNotDeclared),
    /// `[CGP-E044]`: a type in an `@`-path is never declared.
    PathTypeNotDeclared(PathTypeNotDeclared),
}

/// A key names the consumer trait `consumer` where its component `component` belongs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerTraitAsKey {
    /// The consumer trait the key names.
    pub consumer: String,
    /// The component the key should name.
    pub component: String,
}

/// A key, or the component a provider header derives, names the component `component`, which
/// exists but is not in scope; `path` is the path a `use` imports it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentNotImported {
    /// The component the key names.
    pub component: String,
    /// The path a `use` imports it by.
    pub path: String,
}

/// A provider header names its provider trait through the module `module`, which re-exports the
/// trait without its component `component`, so the component the header derives through the
/// same module does not resolve; `trait_path` names the trait through the module that defines
/// its component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentNotInModule {
    /// The component the header derives.
    pub component: String,
    /// The module the header names the trait through.
    pub module: String,
    /// The trait's path through the module that defines its component.
    pub trait_path: String,
}

/// A key, or a provider header, names the component `component`, which its crate `crate_name` does
/// not export, so that no `use` can import it; `exported_trait` is a trait of the component that
/// the crate does export, or that the program names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentPrivate {
    /// The component.
    pub component: String,
    /// The crate that defines the component.
    pub crate_name: String,
    /// The provider trait or the consumer trait of the component, which the program can name.
    pub exported_trait: String,
}

/// A provider header derives the component `derived` from the trait name `written`, but the
/// component of the provider trait `provider_trait` is `component`, because the trait is
/// imported under another name or the component's `name:` renames its key or gives it
/// parameters, or because another struct has the derived name; `attribute` is the header's
/// attribute naming the component explicitly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedComponentName {
    /// The component the header derives.
    pub derived: String,
    /// The trait name the header writes.
    pub written: String,
    /// The provider trait the name resolves to.
    pub provider_trait: String,
    /// The trait's component as declared, with its parameters, and by its path when another struct
    /// has its name.
    pub component: String,
    /// The header's attribute with the component named, such as
    /// `#[cgp_impl(new GreetHello: GreeterComponent)]`, or `None` when the program cannot name it.
    pub attribute: Option<String>,
    /// Whether the module imports the component by name, an import rustc calls unused while
    /// the header derives another name.
    pub imports_component: bool,
}

/// A key `key` names no component, and stripping its `Component` suffix names the consumer
/// trait `consumer`, whose component is `component`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyNamesNoComponent {
    /// The key as written.
    pub key: String,
    /// The consumer trait the key names without its suffix.
    pub consumer: String,
    /// The component of that consumer trait.
    pub component: String,
}

/// A key names no component, and `component` is the closest name of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MisspelledKey {
    /// The key as written.
    pub key: String,
    /// The component with a similar name.
    pub component: String,
}

/// A `type` statement names the abstract type `name`, the short name of whose key is not in scope;
/// `path` is the path a `use` imports it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeNotImported {
    /// The abstract type that the statement names.
    pub name: String,
    /// The path a `use` imports its short name by.
    pub path: String,
}

/// The name in a `type` statement is no abstract type's, and `similar` is the closest one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MisspelledTypeName {
    /// The name as written.
    pub name: String,
    /// The abstract type with a similar name.
    pub similar: String,
}

/// A value names the provider `provider`, which is never declared, for the component `key`;
/// `near_miss` is a provider of that component with a similar name, when one exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderNotDeclared {
    /// The provider the value names.
    pub provider: String,
    /// The component the value is wired for.
    pub key: String,
    /// A provider of that component with a similar name, when one exists.
    pub near_miss: Option<String>,
}

/// `#[cgp_impl(provider)]` names a provider struct that is never declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CgpImplProviderNotDeclared {
    /// The provider the attribute names.
    pub provider: String,
}

/// A type `name` written in the `@`-path of a wiring key or value is never declared;
/// `whole_segment` says the type is a segment of the path by itself, which a lowercase spelling
/// would turn into a symbol, rather than a type nested in a segment's generic arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathTypeNotDeclared {
    /// The type as written.
    pub name: String,
    /// Whether the type is a segment of the path by itself.
    pub whole_segment: bool,
}

/// The message of the fix that imports a component not in scope, the structured form of what
/// [`HelpComponentNotImported`] says: the inserted line, [`component_import_line`], shows the path.
pub const COMPONENT_IMPORT_FIX_MESSAGE: &str = "import the component";

/// The `use` line that imports a component by `path`, as the fix inserts it at the start of a
/// line before an item indented by `indent`: indented the same way, ending with a line break, and
/// followed by a blank line when `module_has_use` is false, since the line then goes before the
/// module's first item rather than before another `use` line.
pub fn component_import_line(path: &str, module_has_use: bool, indent: &str) -> String {
    let blank_line = if module_has_use { "" } else { "\n" };
    format!("{indent}use {path};\n{blank_line}")
}

/// The message that a similar component exists, which its name follows: in a help as text, or in a
/// fix as the edit.
pub const SIMILAR_COMPONENT_MESSAGE: &str = "a component with a similar name exists";

/// The message of the fix that imports the short name of an abstract type's key, the structured
/// form of what [`HelpTypeNotImported`] says.
pub const SHORT_NAME_IMPORT_FIX_MESSAGE: &str = "import the abstract type";

/// The message that a similar abstract type exists, which its name follows: in a help as text, or
/// in a fix as the edit.
pub const SIMILAR_TYPE_MESSAGE: &str = "an abstract type with a similar name exists";

/// The header for the key `key`, which names no component.
fn unknown_key_header(key: &str) -> String {
    format!("[{KEY_NAMES_NO_COMPONENT}] the wiring key `{key}` names no component")
}

/// Plans a consumer trait written as a key (`[CGP-E040]`).
#[cgp_impl(new PlanConsumerTraitAsKey)]
#[default_impl(ConsumerTraitAsKey in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ConsumerTraitAsKey> {
    fn plan_class(&self, name: &ConsumerTraitAsKey) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{CONSUMER_TRAIT_AS_KEY}] the wiring key `{}` is a consumer trait, but a key \
                 names a component",
                name.consumer,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ConsumerTraitAsKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a consumer trait written as a key: the component that the key should name.
#[cgp_impl(new HelpConsumerTraitAsKey)]
#[default_impl(ConsumerTraitAsKey in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ConsumerTraitAsKey> {
    fn class_helps(&self, name: &ConsumerTraitAsKey) -> Vec<String> {
        vec![format!("name its component instead: `{}`", name.component)]
    }
}

/// Plans a component that is not in scope (`[CGP-E041]`).
#[cgp_impl(new PlanComponentNotImported)]
#[default_impl(ComponentNotImported in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ComponentNotImported> {
    fn plan_class(&self, name: &ComponentNotImported) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{COMPONENT_NOT_IMPORTED}] the component `{}` is not in scope",
                name.component
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ComponentNotImported) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a component that is not in scope: the component's import.
#[cgp_impl(new HelpComponentNotImported)]
#[default_impl(ComponentNotImported in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ComponentNotImported> {
    fn class_helps(&self, name: &ComponentNotImported) -> Vec<String> {
        vec![format!("import it with `use {};`", name.path)]
    }
}

/// Plans a component that the module of a header's trait lacks (`[CGP-E041]`), with a note on why
/// the macro looks there, which the header alone does not show.
#[cgp_impl(new PlanComponentNotInModule)]
#[default_impl(ComponentNotInModule in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ComponentNotInModule> {
    fn plan_class(&self, name: &ComponentNotInModule) -> ClassPlan {
        let ComponentNotInModule {
            component, module, ..
        } = name;
        ClassPlan {
            header: format!(
                "[{COMPONENT_NOT_IMPORTED}] the component `{component}` is not in module `{module}`"
            ),
            notes: vec![format!(
                "the header names its provider trait through `{module}`, so the macro names the \
                 trait's component through that module too"
            )],
        }
    }

    fn span_policy(&self, _class: &ComponentNotInModule) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a component that the module of a header's trait lacks: name the trait through its
/// component's module, or re-export the component.
#[cgp_impl(new HelpComponentNotInModule)]
#[default_impl(ComponentNotInModule in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ComponentNotInModule> {
    fn class_helps(&self, name: &ComponentNotInModule) -> Vec<String> {
        let ComponentNotInModule {
            component,
            module,
            trait_path,
        } = name;
        vec![format!(
            "name the trait as `{trait_path}`, through the module that defines its component, or \
             re-export `{component}` from `{module}` beside the trait"
        )]
    }
}

/// Plans a component that its crate does not export (`[CGP-E041]`).
#[cgp_impl(new PlanComponentPrivate)]
#[default_impl(ComponentPrivate in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ComponentPrivate> {
    fn plan_class(&self, name: &ComponentPrivate) -> ClassPlan {
        let ComponentPrivate {
            component,
            crate_name,
            ..
        } = name;
        ClassPlan {
            header: format!(
                "[{COMPONENT_NOT_IMPORTED}] the component `{component}` is private in `{crate_name}`"
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ComponentPrivate) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a component that its crate does not export: ask the crate to export it, since no edit
/// of the program can name it.
#[cgp_impl(new HelpComponentPrivate)]
#[default_impl(ComponentPrivate in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ComponentPrivate> {
    fn class_helps(&self, name: &ComponentPrivate) -> Vec<String> {
        let ComponentPrivate {
            component,
            crate_name,
            exported_trait,
        } = name;
        vec![format!(
            "export `{component}` from `{crate_name}` beside the trait `{exported_trait}`"
        )]
    }
}

/// Plans a derived name that is not the component's (`[CGP-E070]`). A note says why the component's
/// import reads as unused, when the module imports the component by name and the header names its
/// trait under another name.
#[cgp_impl(new PlanDerivedComponentName)]
#[default_impl(DerivedComponentName in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<DerivedComponentName> {
    fn plan_class(&self, name: &DerivedComponentName) -> ClassPlan {
        let DerivedComponentName {
            derived,
            written,
            provider_trait,
            component,
            imports_component,
            ..
        } = name;
        let why = (*imports_component && written != provider_trait).then(|| {
            format!(
                "`{written}` imports `{provider_trait}` under another name, so the import of \
                 `{component}` reads as unused while the header names `{written}`"
            )
        });
        ClassPlan {
            header: format!(
                "[{DERIVED_COMPONENT_NAME}] the header derives the component `{derived}` from the \
                 trait name `{written}`, but the component of `{provider_trait}` is `{component}`"
            ),
            notes: why.into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &DerivedComponentName) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a derived name that is not the component's: the component named in the header's
/// attribute. There is no help when the program cannot name the component.
#[cgp_impl(new HelpDerivedComponentName)]
#[default_impl(DerivedComponentName in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<DerivedComponentName> {
    fn class_helps(&self, name: &DerivedComponentName) -> Vec<String> {
        let Some(attribute) = name.attribute.as_ref() else {
            return Vec::new();
        };
        vec![format!(
            "name the component in the attribute: `{attribute}`"
        )]
    }
}

/// Plans a key that names no component (`[CGP-E042]`).
#[cgp_impl(new PlanKeyNamesNoComponent)]
#[default_impl(KeyNamesNoComponent in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<KeyNamesNoComponent> {
    fn plan_class(&self, name: &KeyNamesNoComponent) -> ClassPlan {
        ClassPlan {
            header: unknown_key_header(&name.key),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &KeyNamesNoComponent) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a key that names no component: the component of the consumer trait that the key was
/// guessed from.
#[cgp_impl(new HelpKeyNamesNoComponent)]
#[default_impl(KeyNamesNoComponent in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<KeyNamesNoComponent> {
    fn class_helps(&self, name: &KeyNamesNoComponent) -> Vec<String> {
        vec![format!(
            "name the component of `{}` instead: `{}`",
            name.consumer, name.component
        )]
    }
}

/// Plans a key that is close to a component's name (`[CGP-E042]`).
#[cgp_impl(new PlanMisspelledKey)]
#[default_impl(MisspelledKey in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<MisspelledKey> {
    fn plan_class(&self, name: &MisspelledKey) -> ClassPlan {
        ClassPlan {
            header: unknown_key_header(&name.key),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &MisspelledKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a key that is close to a component's name: the component.
#[cgp_impl(new HelpMisspelledKey)]
#[default_impl(MisspelledKey in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<MisspelledKey> {
    fn class_helps(&self, name: &MisspelledKey) -> Vec<String> {
        vec![format!("{SIMILAR_COMPONENT_MESSAGE}: `{}`", name.component)]
    }
}

/// Plans an abstract type that is not in scope (`[CGP-E041]`).
#[cgp_impl(new PlanTypeNotImported)]
#[default_impl(TypeNotImported in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<TypeNotImported> {
    fn plan_class(&self, name: &TypeNotImported) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{COMPONENT_NOT_IMPORTED}] the abstract type `{}` is not in scope",
                name.name
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &TypeNotImported) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with an abstract type that is not in scope: the import of its short name.
#[cgp_impl(new HelpTypeNotImported)]
#[default_impl(TypeNotImported in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<TypeNotImported> {
    fn class_helps(&self, name: &TypeNotImported) -> Vec<String> {
        vec![format!("import it with `use {};`", name.path)]
    }
}

/// Plans a name that is close to an abstract type's (`[CGP-E042]`).
#[cgp_impl(new PlanMisspelledTypeName)]
#[default_impl(MisspelledTypeName in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<MisspelledTypeName> {
    fn plan_class(&self, name: &MisspelledTypeName) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{KEY_NAMES_NO_COMPONENT}] the name `{}` in a `type` statement names no abstract \
                 type",
                name.name
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &MisspelledTypeName) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a name that is close to an abstract type's: the abstract type.
#[cgp_impl(new HelpMisspelledTypeName)]
#[default_impl(MisspelledTypeName in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<MisspelledTypeName> {
    fn class_helps(&self, name: &MisspelledTypeName) -> Vec<String> {
        vec![format!("{SIMILAR_TYPE_MESSAGE}: `{}`", name.similar)]
    }
}

/// Plans a wired provider that is not declared (`[CGP-E043]`).
#[cgp_impl(new PlanProviderNotDeclared)]
#[default_impl(ProviderNotDeclared in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ProviderNotDeclared> {
    fn plan_class(&self, name: &ProviderNotDeclared) -> ClassPlan {
        let ProviderNotDeclared { provider, key, .. } = name;
        ClassPlan {
            header: format!(
                "[{PROVIDER_NOT_DECLARED}] the provider `{provider}` wired for `{key}` is not declared"
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &ProviderNotDeclared) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a wired provider that is not declared: a provider with a similar name. There is no
/// help without one.
#[cgp_impl(new HelpProviderNotDeclared)]
#[default_impl(ProviderNotDeclared in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ProviderNotDeclared> {
    fn class_helps(&self, name: &ProviderNotDeclared) -> Vec<String> {
        let ProviderNotDeclared { key, near_miss, .. } = name;
        let help = near_miss.as_ref().map(|near_miss| {
            format!("a provider of `{key}` with a similar name exists: `{near_miss}`")
        });
        help.into_iter().collect()
    }
}

/// Plans a `#[cgp_impl]` provider that is not declared (`[CGP-E038]`).
#[cgp_impl(new PlanCgpImplProviderNotDeclared)]
#[default_impl(CgpImplProviderNotDeclared in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<CgpImplProviderNotDeclared> {
    fn plan_class(&self, name: &CgpImplProviderNotDeclared) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{CGP_IMPL_PROVIDER_NOT_DECLARED}] the provider `{}` is not declared",
                name.provider
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &CgpImplProviderNotDeclared) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a `#[cgp_impl]` provider that is not declared: the `new` keyword, which declares it.
#[cgp_impl(new HelpCgpImplProviderNotDeclared)]
#[default_impl(CgpImplProviderNotDeclared in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<CgpImplProviderNotDeclared> {
    fn class_helps(&self, name: &CgpImplProviderNotDeclared) -> Vec<String> {
        vec![format!(
            "declare it with `#[cgp_impl(new {})]`",
            name.provider
        )]
    }
}

/// Plans a type in an `@`-path that is not declared (`[CGP-E044]`).
#[cgp_impl(new PlanPathTypeNotDeclared)]
#[default_impl(PathTypeNotDeclared in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<PathTypeNotDeclared> {
    fn plan_class(&self, name: &PathTypeNotDeclared) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{PATH_TYPE_NOT_DECLARED}] the type `{}` in a wiring path is not declared",
                name.name
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &PathTypeNotDeclared) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a type in an `@`-path that is not declared, when the type is a segment of the path by
/// itself. There is no help for a type nested in a segment.
#[cgp_impl(new HelpPathTypeNotDeclared)]
#[default_impl(PathTypeNotDeclared in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<PathTypeNotDeclared> {
    fn class_helps(&self, name: &PathTypeNotDeclared) -> Vec<String> {
        let PathTypeNotDeclared {
            name,
            whole_segment,
        } = name;
        let help = whole_segment.then(|| {
            format!(
                "declare or import the type `{name}`, or write the segment in lowercase to make \
                 it a symbol"
            )
        });
        help.into_iter().collect()
    }
}
