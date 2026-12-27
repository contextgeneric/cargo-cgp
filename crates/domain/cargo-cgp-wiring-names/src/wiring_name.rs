//! The rustc-free model and wording for a wiring key or value that does not resolve, including a
//! provider header's derived component key.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`.

use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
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

/// The coded header for a consumer trait written as a key.
pub fn plan_consumer_trait_as_key(name: &ConsumerTraitAsKey) -> String {
    format!(
        "[{CONSUMER_TRAIT_AS_KEY}] the wiring key `{}` is a consumer trait, but a key names a \
         component",
        name.consumer,
    )
}

/// The `help` that names the component the key should name.
pub fn consumer_trait_as_key_help(name: &ConsumerTraitAsKey) -> String {
    format!("name its component instead: `{}`", name.component)
}

/// The coded header for a component that is not in scope.
pub fn plan_component_not_imported(name: &ComponentNotImported) -> String {
    format!(
        "[{COMPONENT_NOT_IMPORTED}] the component `{}` is not in scope",
        name.component
    )
}

/// The `help` that names the component's import.
pub fn component_not_imported_help(name: &ComponentNotImported) -> String {
    format!("import it with `use {};`", name.path)
}

/// The message of the fix that imports a component not in scope, the structured form of
/// [`component_not_imported_help`]: the inserted line, [`component_import_line`], shows the path.
pub const COMPONENT_IMPORT_FIX_MESSAGE: &str = "import the component";

/// The `use` line that imports a component by `path`, as the fix inserts it at the start of a
/// line before an item indented by `indent`: indented the same way, ending with a line break, and
/// followed by a blank line when `module_has_use` is false, since the line then goes before the
/// module's first item rather than before another `use` line.
pub fn component_import_line(path: &str, module_has_use: bool, indent: &str) -> String {
    let blank_line = if module_has_use { "" } else { "\n" };
    format!("{indent}use {path};\n{blank_line}")
}

/// The coded header for a component that the module a header names its trait through lacks.
pub fn plan_component_not_in_module(name: &ComponentNotInModule) -> String {
    let ComponentNotInModule {
        component, module, ..
    } = name;
    format!("[{COMPONENT_NOT_IMPORTED}] the component `{component}` is not in module `{module}`")
}

/// The `note` that says why the macro looks for the component in that module, which the header
/// alone does not show.
pub fn component_not_in_module_note(name: &ComponentNotInModule) -> String {
    format!(
        "the header names its provider trait through `{}`, so the macro names the trait's component \
         through that module too",
        name.module
    )
}

/// The `help` that names the trait through its component's module, or re-exports the component.
pub fn component_not_in_module_help(name: &ComponentNotInModule) -> String {
    let ComponentNotInModule {
        component,
        module,
        trait_path,
    } = name;
    format!(
        "name the trait as `{trait_path}`, through the module that defines its component, or \
         re-export `{component}` from `{module}` beside the trait"
    )
}

/// The coded header for a component that its crate does not export.
pub fn plan_component_private(name: &ComponentPrivate) -> String {
    let ComponentPrivate {
        component,
        crate_name,
        ..
    } = name;
    format!("[{COMPONENT_NOT_IMPORTED}] the component `{component}` is private in `{crate_name}`")
}

/// The `help` that asks the crate to export the component, since no edit of the program can name
/// it.
pub fn component_private_help(name: &ComponentPrivate) -> String {
    let ComponentPrivate {
        component,
        crate_name,
        exported_trait,
    } = name;
    format!("export `{component}` from `{crate_name}` beside the trait `{exported_trait}`")
}

/// The coded header for a derived name that is not the component's.
pub fn plan_derived_component_name(name: &DerivedComponentName) -> String {
    let DerivedComponentName {
        derived,
        written,
        provider_trait,
        component,
        ..
    } = name;
    format!(
        "[{DERIVED_COMPONENT_NAME}] the header derives the component `{derived}` from the trait \
         name `{written}`, but the component of `{provider_trait}` is `{component}`"
    )
}

/// The `note` that says why the component's import reads as unused, when the module imports the
/// component by name and the header names its trait under another name.
pub fn derived_component_name_note(name: &DerivedComponentName) -> Option<String> {
    let DerivedComponentName {
        written,
        provider_trait,
        component,
        imports_component,
        ..
    } = name;
    (*imports_component && written != provider_trait).then(|| {
        format!(
            "`{written}` imports `{provider_trait}` under another name, so the import of \
             `{component}` reads as unused while the header names `{written}`"
        )
    })
}

/// The `help` that names the component in the header's attribute, when the program can name it.
pub fn derived_component_name_help(name: &DerivedComponentName) -> Option<String> {
    let attribute = name.attribute.as_ref()?;
    Some(format!(
        "name the component in the attribute: `{attribute}`"
    ))
}

/// The message of the fix that names the component in the header's attribute, the structured form
/// of [`derived_component_name_help`]; `imports_component` says whether the fix also imports it.
pub fn derived_component_name_fix_message(imports_component: bool) -> &'static str {
    if imports_component {
        "import the component and name it in the attribute"
    } else {
        "name the component in the attribute"
    }
}

/// The message that a similar component exists, which its name follows: in a help as text, or in a
/// fix as the edit.
pub const SIMILAR_COMPONENT_MESSAGE: &str = "a component with a similar name exists";

/// The header for the key `key`, which names no component.
fn unknown_key_header(key: &str) -> String {
    format!("[{KEY_NAMES_NO_COMPONENT}] the wiring key `{key}` names no component")
}

/// The coded header for a key that names no component.
pub fn plan_key_names_no_component(name: &KeyNamesNoComponent) -> String {
    unknown_key_header(&name.key)
}

/// The `help` that names the component of the consumer trait the key was guessed from.
pub fn key_names_no_component_help(name: &KeyNamesNoComponent) -> String {
    format!(
        "name the component of `{}` instead: `{}`",
        name.consumer, name.component
    )
}

/// The coded header for a wired provider that is not declared.
pub fn plan_provider_not_declared(name: &ProviderNotDeclared) -> String {
    let ProviderNotDeclared { provider, key, .. } = name;
    format!("[{PROVIDER_NOT_DECLARED}] the provider `{provider}` wired for `{key}` is not declared")
}

/// The `help` that names a provider with a similar name, or `None` without one.
pub fn provider_not_declared_help(name: &ProviderNotDeclared) -> Option<String> {
    let ProviderNotDeclared { key, near_miss, .. } = name;
    near_miss
        .as_ref()
        .map(|near_miss| format!("a provider of `{key}` with a similar name exists: `{near_miss}`"))
}

/// The coded header for a `#[cgp_impl]` provider that is not declared.
pub fn plan_cgp_impl_provider_not_declared(name: &CgpImplProviderNotDeclared) -> String {
    format!(
        "[{CGP_IMPL_PROVIDER_NOT_DECLARED}] the provider `{}` is not declared",
        name.provider
    )
}

/// The `help` that declares the provider with the `new` keyword.
pub fn cgp_impl_provider_not_declared_help(name: &CgpImplProviderNotDeclared) -> String {
    format!("declare it with `#[cgp_impl(new {})]`", name.provider)
}

/// The coded header for a type in an `@`-path that is not declared.
pub fn plan_path_type_not_declared(name: &PathTypeNotDeclared) -> String {
    format!(
        "[{PATH_TYPE_NOT_DECLARED}] the type `{}` in a wiring path is not declared",
        name.name
    )
}

/// The `help` that names the fix for a type that is a segment of the path by itself, or `None` for
/// a type nested in a segment.
pub fn path_type_not_declared_help(name: &PathTypeNotDeclared) -> Option<String> {
    let PathTypeNotDeclared {
        name,
        whole_segment,
    } = name;
    whole_segment.then(|| {
        format!(
            "declare or import the type `{name}`, or write the segment in lowercase to make it a \
             symbol"
        )
    })
}

/// Plans a consumer trait written as a key (`[CGP-E040]`).
#[cgp_impl(new PlanConsumerTraitAsKey)]
impl ClassPlanner<ConsumerTraitAsKey> {
    fn plan_class(&self, class: &ConsumerTraitAsKey) -> ClassPlan {
        ClassPlan {
            header: plan_consumer_trait_as_key(class),
            notes: Vec::new(),
            helps: vec![consumer_trait_as_key_help(class)],
        }
    }

    fn span_policy(&self, _class: &ConsumerTraitAsKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a component that is not in scope (`[CGP-E041]`).
#[cgp_impl(new PlanComponentNotImported)]
impl ClassPlanner<ComponentNotImported> {
    fn plan_class(&self, class: &ComponentNotImported) -> ClassPlan {
        ClassPlan {
            header: plan_component_not_imported(class),
            notes: Vec::new(),
            helps: vec![component_not_imported_help(class)],
        }
    }

    fn span_policy(&self, _class: &ComponentNotImported) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a component that the module of a header's trait lacks (`[CGP-E041]`), with the reason the
/// macro looks there.
#[cgp_impl(new PlanComponentNotInModule)]
impl ClassPlanner<ComponentNotInModule> {
    fn plan_class(&self, class: &ComponentNotInModule) -> ClassPlan {
        ClassPlan {
            header: plan_component_not_in_module(class),
            notes: vec![component_not_in_module_note(class)],
            helps: vec![component_not_in_module_help(class)],
        }
    }

    fn span_policy(&self, _class: &ComponentNotInModule) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a component that its crate does not export (`[CGP-E041]`).
#[cgp_impl(new PlanComponentPrivate)]
impl ClassPlanner<ComponentPrivate> {
    fn plan_class(&self, class: &ComponentPrivate) -> ClassPlan {
        ClassPlan {
            header: plan_component_private(class),
            notes: Vec::new(),
            helps: vec![component_private_help(class)],
        }
    }

    fn span_policy(&self, _class: &ComponentPrivate) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a derived name that is not the component's (`[CGP-E070]`), with a note when the
/// component's import reads as unused, and a help when the program can name the component.
#[cgp_impl(new PlanDerivedComponentName)]
impl ClassPlanner<DerivedComponentName> {
    fn plan_class(&self, class: &DerivedComponentName) -> ClassPlan {
        ClassPlan {
            header: plan_derived_component_name(class),
            notes: derived_component_name_note(class).into_iter().collect(),
            helps: derived_component_name_help(class).into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &DerivedComponentName) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a key that names no component (`[CGP-E042]`).
#[cgp_impl(new PlanKeyNamesNoComponent)]
impl ClassPlanner<KeyNamesNoComponent> {
    fn plan_class(&self, class: &KeyNamesNoComponent) -> ClassPlan {
        ClassPlan {
            header: plan_key_names_no_component(class),
            notes: Vec::new(),
            helps: vec![key_names_no_component_help(class)],
        }
    }

    fn span_policy(&self, _class: &KeyNamesNoComponent) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a key that is close to a component's name (`[CGP-E042]`).
#[cgp_impl(new PlanMisspelledKey)]
impl ClassPlanner<MisspelledKey> {
    fn plan_class(&self, class: &MisspelledKey) -> ClassPlan {
        ClassPlan {
            header: unknown_key_header(&class.key),
            notes: Vec::new(),
            helps: vec![format!(
                "{SIMILAR_COMPONENT_MESSAGE}: `{}`",
                class.component
            )],
        }
    }

    fn span_policy(&self, _class: &MisspelledKey) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a wired provider that is not declared (`[CGP-E043]`), with a help for a near miss.
#[cgp_impl(new PlanProviderNotDeclared)]
impl ClassPlanner<ProviderNotDeclared> {
    fn plan_class(&self, class: &ProviderNotDeclared) -> ClassPlan {
        ClassPlan {
            header: plan_provider_not_declared(class),
            notes: Vec::new(),
            helps: provider_not_declared_help(class).into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &ProviderNotDeclared) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a `#[cgp_impl]` provider that is not declared (`[CGP-E038]`).
#[cgp_impl(new PlanCgpImplProviderNotDeclared)]
impl ClassPlanner<CgpImplProviderNotDeclared> {
    fn plan_class(&self, class: &CgpImplProviderNotDeclared) -> ClassPlan {
        ClassPlan {
            header: plan_cgp_impl_provider_not_declared(class),
            notes: Vec::new(),
            helps: vec![cgp_impl_provider_not_declared_help(class)],
        }
    }

    fn span_policy(&self, _class: &CgpImplProviderNotDeclared) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Plans a type in an `@`-path that is not declared (`[CGP-E044]`), with a help for a whole
/// segment.
#[cgp_impl(new PlanPathTypeNotDeclared)]
impl ClassPlanner<PathTypeNotDeclared> {
    fn plan_class(&self, class: &PathTypeNotDeclared) -> ClassPlan {
        ClassPlan {
            header: plan_path_type_not_declared(class),
            notes: Vec::new(),
            helps: path_type_not_declared_help(class).into_iter().collect(),
        }
    }

    fn span_policy(&self, _class: &PathTypeNotDeclared) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
