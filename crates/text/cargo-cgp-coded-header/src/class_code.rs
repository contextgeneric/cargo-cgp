//! Telling a class's code from the other codes.

/// Whether a headline opens with the code of an error class, `[CGP-E0xx]`. A code from `CGP-E100`
/// on names a step or a root cause of a dependency chain instead.
pub fn carries_class_code(header: &str) -> bool {
    header.starts_with("[CGP-E0")
}
