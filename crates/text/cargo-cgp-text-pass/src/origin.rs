//! Who built a message.

/// Who built the message that the passes clean up, which decides how much of them applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The tool built or rewrote the diagnostic, so every pass applies and a path shows as a bare
    /// `@…`, the way the tool's own sentences name one.
    Rewritten,
    /// rustc built the diagnostic and the tool left it alone. The passes then change a message only
    /// where they recover a CGP encoding (a `Symbol!`, a path, a type-level list, or an unmet
    /// `HasField` bound), so a plain Rust message stays exactly as rustc printed it; a path shows
    /// in its `Path!(@…)` form, since the reader meets it as a type.
    Untransformed,
}
