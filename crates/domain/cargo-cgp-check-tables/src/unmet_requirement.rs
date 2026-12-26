//! What the message of a failed check says is not met.

/// The requirement that the main message `text` of an `E0277` says is not met, such as
/// `ShowByte: IsProviderFor<ShowerComponent, App>`, or `None` for any other message.
pub fn unmet_requirement_in_text(text: &str) -> Option<&str> {
    let (requirement, _) = text.strip_prefix("the trait bound `")?.split_once('`')?;
    Some(requirement)
}

/// Whether `requirement` is on the context that is printed as `context`, or on a provider for it.
pub fn is_for_context(requirement: &str, context: &str) -> bool {
    requirement.starts_with(&format!("{context}: "))
        || requirement.ends_with(&format!(", {context}>"))
}
