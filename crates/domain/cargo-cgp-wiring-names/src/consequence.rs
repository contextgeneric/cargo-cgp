//! Recognizing, by rustc's text, an overflow that a wrong wiring name leads to.

use cargo_cgp_signals::overflow_requirement_in_text;
use cargo_cgp_stage::{UnprovableContext, UnprovableRequirement};
use cargo_cgp_trait_misuse::is_instance_of_type;

/// Whether `text` is the message of an overflow on one of the `unprovable` requirements that a
/// wiring entry with an unresolved key or value left (`overflow evaluating the requirement `Person:
/// CanGreet``), so that it follows from the entry's own error.
///
/// A recorded requirement stops before the component's parameters, so the overflow's may go on with
/// a consumer trait's arguments (`<`) or the rest of a check's (`>`, `,`). The message has to end
/// with its requirement.
pub fn is_unresolved_wiring_overflow(text: &str, unprovable: &[UnprovableRequirement]) -> bool {
    let requirement = overflow_requirement_in_text(text).and_then(|rest| rest.strip_suffix('`'));
    let Some(requirement) = requirement else {
        return false;
    };
    unprovable.iter().any(|unprovable| {
        // The type of a closure holds a `: ` too, so the context ends where the trait is found.
        let places = requirement.match_indices(": ");
        places.into_iter().any(|(end, colon)| {
            let of_trait = requirement[end + colon.len()..].strip_prefix(&unprovable.required);
            of_trait.is_some_and(|rest| rest.is_empty() || rest.starts_with(['<', '>', ',']))
                && covers(&unprovable.context, &requirement[..end])
        })
    })
}

/// Whether `context` stands for the type `ty`, as the compiler prints it.
fn covers(context: &UnprovableContext, ty: &str) -> bool {
    match context {
        UnprovableContext::Exactly(context) => ty == context,
        UnprovableContext::AnyInstanceOf { context, params } => {
            is_instance_of_type(ty, context, params)
        }
    }
}
