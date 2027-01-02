//! Where a crash is reported.

/// Where a crash in the driver is reported: the ICE report rustc prints for a compiler panic names
/// it, and so does the note on a diagnostic the emitter shows untransformed after a panic of its
/// own.
pub const BUG_REPORT_URL: &str = "https://github.com/contextgeneric/cargo-cgp/issues";
