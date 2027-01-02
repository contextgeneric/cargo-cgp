//! Recognizing rustc's advice on an overflow.

/// Whether a `help` is rustc's advice to raise the recursion limit, which an `E0275` overflow
/// carries. A wiring lookup that never resolves is not fixed by a higher limit, so the emitter
/// drops it from a rewritten wiring overflow.
pub fn is_recursion_limit_help_text(text: &str) -> bool {
    text.contains("consider increasing the recursion limit")
}
