//! Taking a coded headline apart.

/// Split a coded headline `[CGP-Exxx] sentence` into its code and its sentence.
pub fn split_code(header: &str) -> Option<(&str, &str)> {
    let rest = header.strip_prefix('[')?;
    let (code, sentence) = rest.split_once("] ")?;
    code.starts_with("CGP-E").then_some((code, sentence))
}
