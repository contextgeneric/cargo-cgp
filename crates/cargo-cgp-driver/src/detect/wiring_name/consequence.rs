//! Recognizing, by rustc's text, what a wrong wiring name leads to.

use cargo_cgp_signals::overflow_requirement_rest;

/// Whether `text` is the message of an overflow on one of the `unprovable` requirements that a
/// wiring entry with an unresolved value left (`overflow evaluating the requirement `Person:
/// CanGreet``), so that it follows from the entry's own error.
///
/// A recorded requirement stops before the component's parameters, so the overflow's may go on with
/// a consumer trait's arguments (`<`) or the rest of a check's (`>`, `,`). The message has to end
/// with its requirement.
pub fn is_unresolved_wiring_overflow(text: &str, unprovable: &[String]) -> bool {
    let requirement = overflow_requirement_rest(text).and_then(|rest| rest.strip_suffix('`'));
    let Some(requirement) = requirement else {
        return false;
    };
    unprovable.iter().any(|unprovable| {
        requirement
            .strip_prefix(unprovable.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['<', '>', ',']))
    })
}

/// Whether `text` is rustc's `E0107` on the struct `name` without the arguments that it takes.
pub fn is_missing_generics_text(text: &str, name: &str) -> bool {
    text == format!("missing generics for struct `{name}`")
}
