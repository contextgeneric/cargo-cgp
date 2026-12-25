//! The codes of the mistakes in wiring entries that collide or that the orphan rule rejects. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E010`: the same key is wired more than once directly.
pub const DUPLICATE_WIRING: &str = "CGP-E010";

/// `CGP-E011`: two entries wire overlapping but distinct keys, so one cannot claim what the other
/// already covers: a generic entry over a specific one, a key over a namespace forwarding, or a
/// path that covers another.
pub const OVERLAPPING_WIRING: &str = "CGP-E011";

/// `CGP-E012`: a context joins more than one namespace (or a bare-key `for` loop, which lowers the
/// same way), so two blanket forwardings cover every key and overlap.
pub const MULTIPLE_NAMESPACES: &str = "CGP-E012";

/// `CGP-E013`: a direct wiring collides with an `open` or namespace redirect of the same key, so
/// the direct entry never takes effect.
pub const REDIRECT_COLLISION: &str = "CGP-E013";

/// `CGP-E014`: the same key is redirected more than once.
pub const DUPLICATE_REDIRECT: &str = "CGP-E014";

/// `CGP-E022`: a namespace registration the orphan rule rejects. Stamped on an `E0210` (or its
/// sibling `E0117`) whose generated impl is a foreign namespace trait implemented for a foreign
/// key.
pub const ORPHAN_FOREIGN_NAMESPACE: &str = "CGP-E022";
