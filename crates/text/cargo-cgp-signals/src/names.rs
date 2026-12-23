//! The messages whose subject the tool reads.

/// The text after the lead of an `E0275`'s ``overflow evaluating the requirement `…` `` message:
/// the requirement and its closing backtick, or `None` for any other message. Each caller reads the
/// requirement off the rest itself.
pub fn overflow_requirement_rest(text: &str) -> Option<&str> {
    text.strip_prefix("overflow evaluating the requirement `")
}

/// The name an `E0425` ``cannot find type `Name` in this scope`` message names, or `None` for any
/// other message.
pub fn unresolved_type_name(text: &str) -> Option<&str> {
    text.strip_prefix("cannot find type `")?
        .strip_suffix("` in this scope")
}
