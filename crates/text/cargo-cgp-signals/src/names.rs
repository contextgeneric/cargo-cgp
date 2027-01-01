//! The messages whose subject the tool reads.

use cargo_cgp_item_names::IS_PROVIDER_FOR_TRAIT;

/// The lead of an `E0119`'s message, up to the trait.
const CONFLICT_LEAD: &str = "conflicting implementations of trait `";

/// The text after the lead of an `E0275`'s ``overflow evaluating the requirement `…` `` message:
/// the requirement and its closing backtick, or `None` for any other message. Each caller reads the
/// requirement off the rest itself.
pub fn overflow_requirement_in_text(text: &str) -> Option<&str> {
    text.strip_prefix("overflow evaluating the requirement `")
}

/// The trait's own name in a bound that the compiler prints, `Context: Trait<…>`, without the
/// trait's module or its arguments, or `None` for a requirement that is no trait bound.
pub fn required_trait_name(requirement: &str) -> Option<&str> {
    let (_, trait_ref) = requirement.split_once(": ")?;
    own_name_of_trait(trait_ref)
}

/// The trait in a bound that the compiler prints, `Context: Trait<…>`, with its arguments as the
/// compiler writes them, or `None` for a requirement that is no trait bound.
pub fn required_trait(requirement: &str) -> Option<&str> {
    let (_, trait_ref) = requirement.split_once(": ")?;
    Some(trait_ref)
}

/// The trait in a bound that the compiler prints, `Context: Trait<…>`, without its arguments, or
/// `None` for a requirement that is no trait bound. It is the path of the trait as the compiler
/// writes it, `greeting::CanGreet` where two traits have the name and `CanGreet` otherwise.
pub fn required_trait_path(requirement: &str) -> Option<&str> {
    let (_, trait_ref) = requirement.split_once(": ")?;
    trait_ref.split('<').next()
}

/// The type in a bound that the compiler prints, `Context<…>: Trait<…>`, as the compiler writes it,
/// or `None` for a requirement that is no trait bound.
pub fn required_type(requirement: &str) -> Option<&str> {
    let (subject, _) = requirement.split_once(": ")?;
    Some(subject)
}

/// The type and the trait of a requirement on a trait without arguments, each as the compiler
/// prints it. The requirement has one of two forms:
///
/// - **a bound,** as `App: CanGreet`
/// - **an associated type,** as `<App as HasErrorType>::Error == _`, with any type after the `==`
///
/// `None` for any other text, and for a trait with arguments.
pub fn subject_and_trait(requirement: &str) -> Option<(&str, &str)> {
    let (subject, trait_path) = match requirement.split_once(" == ") {
        // The type before the last `>::` holds the trait, since the name after it has no argument.
        Some((projection, _)) => projection
            .strip_prefix('<')?
            .rsplit_once(">::")?
            .0
            .rsplit_once(" as ")?,
        // A `: ` in an argument of the type comes before the one of the bound.
        None => requirement.rsplit_once(": ")?,
    };
    let has_arguments = trait_path.contains(['<', '>']);
    (!has_arguments).then_some((subject, trait_path))
}

/// The own name of the trait that is printed as `trait_ref`, without its module and its arguments.
/// The compiler prints the module where two traits have one name.
pub fn own_name_of_trait(trait_ref: &str) -> Option<&str> {
    trait_ref.split('<').next()?.rsplit("::").next()
}

/// The name an `E0425` ``cannot find type `Name` in this scope`` message names, or `None` for any
/// other message.
pub fn unresolved_type_in_text(text: &str) -> Option<&str> {
    text.strip_prefix("cannot find type `")?
        .strip_suffix("` in this scope")
}

/// The type that an `E0119` is about, such as `App<u8>` in ``conflicting implementations of trait
/// `CanShow` for type `App<u8>` ``, or `None` for any other message. A conflict of two impls that
/// each cover many types names none.
pub fn conflicting_type_in_text(text: &str) -> Option<&str> {
    let (_, ty) = text
        .strip_prefix(CONFLICT_LEAD)?
        .rsplit_once("` for type `")?;
    ty.strip_suffix('`')
}

/// The trait that an `E0119` is about with its arguments, such as `CanShow<u8>`, or `None` for any
/// other message.
pub fn conflicting_trait_in_text(text: &str) -> Option<&str> {
    let (trait_ref, _) = text.strip_prefix(CONFLICT_LEAD)?.split_once('`')?;
    Some(trait_ref)
}

/// The type that `ty` points to, through every reference and every `Box`, `Rc`, `Arc`, and `Pin`:
/// `App` for `&'a mut Arc<App>`. A method is looked up through these pointers, so a call on one can
/// need a trait of the type behind it. The pointers are known by their names.
pub fn behind_pointers(mut ty: &str) -> &str {
    loop {
        let behind = match ty.strip_prefix('&') {
            Some(referent) => {
                let without_lifetime = match referent.strip_prefix('\'') {
                    Some(lifetime) => lifetime.split_once(' ').map(|(_, rest)| rest),
                    None => Some(referent),
                };
                without_lifetime.map(|rest| rest.strip_prefix("mut ").unwrap_or(rest))
            }
            None => ["Box<", "Rc<", "Arc<", "Pin<"]
                .iter()
                .find_map(|pointer| ty.strip_prefix(pointer)?.strip_suffix('>')),
        };
        let Some(behind) = behind else {
            return ty;
        };
        ty = behind;
    }
}

/// Whether `message` names the component `marker` in an `IsProviderFor<…>` bound, which is how an
/// `E0277` on a `#[check_providers]` entry reports the component it is about. `marker` is the path
/// that rustc gives the component's marker.
///
/// Postcondition: a name in the bound counts when it is the whole path or its last segments, so a
/// component whose name merely extends another's does not stand in for it.
pub fn names_component(message: &str, marker: &str) -> bool {
    message
        .split(&format!("{IS_PROVIDER_FOR_TRAIT}<"))
        .skip(1)
        .map(bound_component)
        .any(|named| marker == named || marker.ends_with(&format!("::{named}")))
}

/// The component name at the head of a rendered `IsProviderFor<…>` argument list: everything up to
/// the first `,`, `>`, `<`, or space.
fn bound_component(rendered: &str) -> &str {
    let end = rendered
        .find([',', '>', '<', ' '])
        .unwrap_or(rendered.len());
    &rendered[..end]
}

/// The trait of the one function without a receiver that rustc found for a method call, by its path
/// as the note `` the candidate is defined in the trait `shop::Greeter` `` prints it. `None` for
/// any other message, such as one of several candidates or one on an impl.
pub fn candidate_trait_in_text(text: &str) -> Option<&str> {
    text.strip_prefix("the candidate is defined in the trait `")?
        .strip_suffix('`')
}
